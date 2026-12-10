pub(crate) mod bindings;
mod cache;
mod error;
mod exchange;
pub(crate) mod extension;
mod imports;
mod limits;
mod load;
mod reach;
mod request;
mod services;
mod shared;
mod state;
mod stub;
mod ui;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::time::{error::Elapsed, timeout_at, Instant};
use wasmtime::component::{HasSelf, Linker};
use wasmtime::{
    Config, Engine, InstanceAllocationStrategy, PoolConcurrencyLimitError, PoolingAllocationConfig,
    Store, WasmBacktraceDetails,
};

use crate::api::Chain;
use crate::api::HostCalls;
use bindings::exports::hestia::kernel::{
    commands, lifecycle, on_job_done, on_schedule, settings_changed,
};
use cache::Cache;
pub use error::{GuestError, SandboxError};
pub(crate) use extension::{Budget, Extension, Kept};
pub use imports::jobs::{Invocation, JobOutcome};
pub(crate) use imports::log::PluginLog;
pub use imports::programs::launch::Program as HeldProgram;
pub(crate) use imports::programs::verified;
use imports::settings;
use kernel::grant::Reserved;
use limits::admission::Admission;
use limits::memory::{self, MemoryCap};
use limits::pools::UiCalls;
use limits::ticker::Ticker;
pub use limits::Limits;
pub(crate) use load::guest_export;
pub use load::{Loaded, Opened};
pub(crate) use reach::Reach;
pub use services::{Answer, Badge, Marked, NoticeLevel, Services};
use shared::Shared;
use state::Call;
pub(crate) use state::State;
pub(crate) use ui::{FetchRequest, SUBSCRIPTIONS_PER_CONNECTION};

const CANCEL_POLL: Duration = Duration::from_millis(100);

enum Entry<'a> {
    Init(&'a lifecycle::GuestIndices),
    SettingChanged(&'a settings_changed::GuestIndices, &'a str, &'a str),
    Extension(&'a dyn Extension),
    Command(&'a commands::GuestIndices, &'a str, &'a str),
    Tick(&'a on_schedule::GuestIndices, &'a str),
    JobDone(&'a on_job_done::GuestIndices, &'a String, &'a JobOutcome),
}

/// Calls need a tokio runtime; dropping a call's future stops the guest.
pub struct Sandbox {
    engine: Engine,
    linker: Linker<State>,
    cache: Cache,
    admission: Admission,
    ticker: Ticker,
    limits: Limits,
    online: Arc<AtomicBool>,
    shared: Shared,
    ui: UiCalls,
}

impl Sandbox {
    /// `key_file` must not be under `meta/`, which downloads write to.
    pub fn new(cache_dir: PathBuf, key_file: &Path, limits: Limits) -> Result<Self, SandboxError> {
        let engine = Engine::new(&engine_config(&limits)).map_err(SandboxError::Engine)?;
        let mut linker = Linker::new(&engine);
        wasmtime_wasi::p2::add_to_linker_async(&mut linker).map_err(SandboxError::Engine)?;
        wasmtime_wasi_http::p2::add_only_http_to_linker_async(&mut linker)
            .map_err(SandboxError::Engine)?;
        bindings::Host_::add_to_linker::<State, HasSelf<State>>(&mut linker, |state| state)
            .map_err(SandboxError::Engine)?;
        crate::api::link(&mut linker)?;
        let ticker =
            Ticker::start(engine.clone()).map_err(|error| SandboxError::Engine(error.into()))?;
        let shared = Shared::new(Arc::new(services::Unavailable), &limits);
        Ok(Sandbox {
            cache: Cache::open(cache_dir, key_file)?,
            admission: Admission::new(limits.clone()),
            engine,
            linker,
            ticker,
            limits,
            online: Arc::new(AtomicBool::new(true)),
            shared,
            ui: UiCalls::default(),
        })
    }

    pub fn with_services(mut self, services: Arc<dyn Services>) -> Self {
        self.shared.services = services;
        self
    }

    pub fn set_calls(&self, calls: Arc<dyn HostCalls>) {
        if self.shared.calls.set(calls).is_err() {
            tracing::warn!("the host calls were already set");
        }
    }

    /// `ipc.connect` refuses these at connection time whatever a grant or a symlink says.
    pub fn reserve_endpoints(&self, endpoints: Vec<String>) {
        let own = Reserved {
            endpoints,
            ..Reserved::default()
        };
        if self.shared.own.set(own).is_err() {
            tracing::warn!("the reserved endpoints were already set");
        }
    }

    pub fn set_online(&self, online: bool) {
        self.online.store(online, Ordering::Relaxed);
    }

    pub fn set_developer(&self, on: bool) {
        self.shared.developer.store(on, Ordering::Relaxed);
    }

    pub(crate) fn developer_flag(&self) -> Arc<AtomicBool> {
        self.shared.developer.clone()
    }

    /// Drops cached state so a plugin installed under the same id starts from its disk.
    pub fn forget(&self, plugin: &str) {
        self.cache.forget(plugin);
        if let Some(dir) = self.shared.services.state_dir(plugin) {
            self.shared.files.forget(&dir);
        }
    }

    /// A component without `lifecycle` succeeds.
    pub async fn init(&self, loaded: &Loaded) -> Result<(), SandboxError> {
        let Some(indices) = &loaded.lifecycle else {
            return Ok(());
        };
        let budget = self.limits.init_timeout;
        self.run(loaded, budget, Call::default(), Entry::Init(indices))
            .await
    }

    /// A plugin that fails the notice keeps the stored value.
    pub async fn change_setting(
        &self,
        loaded: &Loaded,
        key: &str,
        value: &str,
    ) -> Result<(), SandboxError> {
        settings::save_setting(&self.shared, &loaded.plugin, key, value)
            .await
            .map_err(SandboxError::Setting)?;
        let Some(indices) = &loaded.settings_changed else {
            return Ok(());
        };
        let person = Call {
            person: true,
            ..Call::default()
        };
        let budget = self.limits.event_timeout;
        self.run(
            loaded,
            budget,
            person,
            Entry::SettingChanged(indices, key, value),
        )
        .await
    }

    pub(crate) async fn extend(
        &self,
        loaded: &Loaded,
        chain: Chain,
        extension: &dyn Extension,
    ) -> Result<(), SandboxError> {
        let call = Call {
            chain,
            ..Call::default()
        };
        let budget = match extension.budget() {
            Budget::Event => self.limits.event_timeout,
            Budget::Hook => self.limits.hook_timeout,
            Budget::Request => self.limits.request_timeout,
        };
        self.run(loaded, budget, call, Entry::Extension(extension))
            .await
    }

    pub async fn command(
        &self,
        loaded: &Loaded,
        command: &str,
        args: &str,
        invocation: Invocation,
    ) -> Result<(), SandboxError> {
        let Some(indices) = &loaded.commands else {
            return Err(SandboxError::Unprovided("commands"));
        };
        let budget = self.limits.command_timeout;
        let call = invocation.into_call();
        self.run(loaded, budget, call, Entry::Command(indices, command, args))
            .await
    }

    /// A plugin that does not listen succeeds.
    pub async fn tick(&self, loaded: &Loaded, schedule: &str) -> Result<(), SandboxError> {
        let Some(indices) = &loaded.on_schedule else {
            return Ok(());
        };
        if let Some(data) = self.shared.services.data_dir(&loaded.plugin) {
            if !self.shared.quota.admits(&loaded.plugin, data).await {
                tracing::warn!(
                    plugin = loaded.plugin,
                    "tick refused: data is over its quota"
                );
                return Err(SandboxError::OverQuota(loaded.plugin.clone()));
            }
        }
        let budget = self.limits.event_timeout;
        self.run(
            loaded,
            budget,
            Call::default(),
            Entry::Tick(indices, schedule),
        )
        .await
    }

    /// A plugin that does not listen succeeds.
    pub async fn job_done(
        &self,
        loaded: &Loaded,
        job: &String,
        outcome: &JobOutcome,
    ) -> Result<(), SandboxError> {
        let Some(indices) = &loaded.on_job_done else {
            return Ok(());
        };
        let budget = self.limits.event_timeout;
        self.run(
            loaded,
            budget,
            Call::default(),
            Entry::JobDone(indices, job, outcome),
        )
        .await
    }

    /// `false` when the plugin has no wake-ups left.
    pub fn spend_wakeup(&self, plugin: &str) -> bool {
        self.shared.wakeups.spend(plugin)
    }

    pub(crate) fn spend_event(&self, plugin: &str) -> Result<(), Duration> {
        self.shared.events.take(plugin)
    }

    pub async fn store_secret(
        &self,
        plugin: &str,
        key: &str,
        value: &str,
    ) -> Result<(), SandboxError> {
        settings::save_secret(&self.shared, plugin, key, value)
            .await
            .map_err(SandboxError::Setting)
    }

    async fn run(
        &self,
        loaded: &Loaded,
        budget: Duration,
        call: Call,
        entry: Entry<'_>,
    ) -> Result<(), SandboxError> {
        let plugin = loaded.plugin.as_str();
        let call = Call {
            chain: call.chain.enter(plugin)?,
            ..call
        };
        let start = Instant::now();
        let _permit = match timeout_at(start + budget, self.admission.admit(plugin)).await {
            Ok(Ok(permit)) => permit,
            Ok(Err(_)) | Err(_) => return Err(SandboxError::Saturated(plugin.to_owned())),
        };
        let _ticking = self.ticker.running();
        let pause = call.pause.clone();
        let cancelled = matches!(entry, Entry::Command(..)).then(|| call.cancelled.clone());
        let mut store = self.store(plugin, call, loaded.reach.clone());
        let outcome = {
            let mut guest = pin!(async {
                let instance = loaded.pre.instantiate_async(&mut store).await?;
                match entry {
                    Entry::Init(indices) => {
                        indices
                            .load(&mut store, &instance)?
                            .call_init(&mut store)
                            .await
                    }
                    Entry::Extension(extension) => {
                        extension.call(&mut store, &instance, &loaded.pre).await
                    }
                    Entry::SettingChanged(indices, key, value) => {
                        indices
                            .load(&mut store, &instance)?
                            .call_changed(&mut store, key, value)
                            .await
                    }
                    Entry::Command(indices, command, args) => {
                        indices
                            .load(&mut store, &instance)?
                            .call_run(&mut store, command, args)
                            .await
                    }
                    Entry::Tick(indices, schedule) => {
                        indices
                            .load(&mut store, &instance)?
                            .call_tick(&mut store, schedule)
                            .await
                    }
                    Entry::JobDone(indices, job, outcome) => {
                        indices
                            .load(&mut store, &instance)?
                            .call_finished(&mut store, job, outcome)
                            .await
                    }
                }
            });
            let timed = async {
                loop {
                    let deadline = start + budget + pause.paused();
                    match timeout_at(deadline, &mut guest).await {
                        Err(_) if start + budget + pause.paused() > Instant::now() => continue,
                        outcome => break outcome,
                    }
                }
            };
            tokio::select! {
                outcome = timed => outcome,
                () = dropped_after_cancel(cancelled, self.limits.cancel_grace) => {
                    tracing::warn!(plugin, "command ignored its cancel; call dropped");
                    return Err(SandboxError::Stopped);
                }
            }
        };
        self.settle(plugin, outcome, store.data().memory.exceeded)
    }

    fn store(&self, plugin: &str, call: Call, reach: Arc<Reach>) -> Store<State> {
        let online = self.online.load(Ordering::Relaxed);
        let memory = MemoryCap::new(self.limits.memory_bytes);
        let mut store = Store::new(
            &self.engine,
            State::new(plugin, online, memory, self.shared.clone(), call, reach),
        );
        store.limiter(|state| &mut state.memory);
        store.set_epoch_deadline(1);
        store.epoch_deadline_async_yield_and_update(1);
        store
    }

    fn settle(
        &self,
        plugin: &str,
        outcome: Result<wasmtime::Result<Result<(), GuestError>>, Elapsed>,
        memory_exceeded: bool,
    ) -> Result<(), SandboxError> {
        let failure = match outcome {
            Ok(Ok(Ok(()))) => return Ok(()),
            Ok(Ok(Err(error))) => return Err(SandboxError::Guest(error)),
            Err(_) => SandboxError::Timeout,
            Ok(Err(error)) if error.is::<PoolConcurrencyLimitError>() => {
                tracing::error!(plugin, %error, "the instance pool is full; not counted as a trap");
                return Err(SandboxError::Exhausted);
            }
            Ok(Err(_)) if memory_exceeded => SandboxError::Memory,
            Ok(Err(error)) => {
                if self.shared.developer.load(Ordering::Relaxed) {
                    tracing::warn!(target: "plugin", plugin, "trapped\n{error:?}");
                }
                SandboxError::Trapped(error.root_cause().to_string())
            }
        };
        tracing::warn!(plugin, %failure, "plugin call failed");
        if self.admission.record_trap(plugin) {
            tracing::warn!(plugin, "plugin reached its trap limit");
            return Err(SandboxError::TrapLimit(Box::new(failure)));
        }
        Err(failure)
    }
}

async fn dropped_after_cancel(cancelled: Option<Arc<AtomicBool>>, grace: Duration) {
    let Some(cancelled) = cancelled else {
        return std::future::pending().await;
    };
    while !cancelled.load(Ordering::Relaxed) {
        tokio::time::sleep(CANCEL_POLL).await;
    }
    tokio::time::sleep(grace).await;
}

fn engine_config(limits: &Limits) -> Config {
    let slots = limits.pool_slots as u32;
    let mut pool = PoolingAllocationConfig::new();
    pool.total_component_instances(slots)
        .total_core_instances(slots * 4)
        .total_memories(slots * 2)
        .total_tables(slots * 2)
        .max_core_instances_per_component(memory::CORE_INSTANCES_PER_STORE as u32)
        .max_memories_per_component(memory::MEMORIES_PER_STORE as u32)
        .max_tables_per_component(memory::TABLES_PER_STORE as u32)
        .max_memory_size(limits.memory_bytes);
    let mut config = Config::new();
    config
        .wasm_component_model(true)
        .epoch_interruption(true)
        .wasm_backtrace_details(WasmBacktraceDetails::Enable)
        .allocation_strategy(InstanceAllocationStrategy::Pooling(pool));
    config
}
