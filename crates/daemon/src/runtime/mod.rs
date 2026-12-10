//! The daemon's long-lived collaborators.

mod cancellations;
mod claims;
mod entries;
mod event_hub;
mod host_work;
mod process;
mod surface;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

use engine::{Engine, ProcessSupervisor};
use host::{Limits, Plugins, Sandbox};
use proto::error::ErrorInfo;
use tokio::sync::Notify;

pub use cancellations::Cancellations;
pub use claims::{create_key, Claim, Claims, JobKind};
pub use entries::{entry_changed, instance_info, resolve_scope, server_info, stable_id, Entry};
pub use event_hub::EventHub;
#[cfg(test)]
pub(crate) use host_work::tests::{registry, Owner};
pub use process::{jvm_hooked, launch_server, start_error, stop_server};
pub use surface::Surface;

use crate::jobs::{Admitted, Jobs};

pub struct Runtime {
    engine: Arc<Engine>,
    plugins: Arc<Plugins>,
    sandbox: Option<Arc<Sandbox>>,
    hub: Arc<EventHub>,
    surface: Arc<Surface>,
    jobs: Jobs,
    claims: Claims,
    processes: Arc<ProcessSupervisor>,
    log_path: PathBuf,
    cancellations: Cancellations,
    started: Instant,
    stop: Notify,
    stop_processes: AtomicBool,
}

impl Runtime {
    pub fn new(log_path: PathBuf) -> Self {
        Runtime::over(Engine::new(None), log_path)
    }

    /// Build over a given engine, the seam a test crosses to use a temporary
    /// data home.
    pub fn over(engine: Engine, log_path: PathBuf) -> Self {
        Runtime::over_with(engine, log_path, engine::builtins())
    }

    pub fn over_with(
        engine: Engine,
        log_path: PathBuf,
        builtins: Vec<Arc<dyn host::Builtin>>,
    ) -> Self {
        let home = engine.data_home();
        let hub = Arc::new(EventHub::default());
        let surface = Arc::new(Surface::new(hub.clone(), home.to_path_buf()));
        let sandbox = match Sandbox::new(
            home.join("meta").join("plugins"),
            &home.join("plugins.key"),
            Limits::default(),
        ) {
            Ok(sandbox) => Some(Arc::new(sandbox.with_services(surface.clone()))),
            Err(error) => {
                tracing::error!(%error, "the plugin sandbox did not start; WASM plugins will not run");
                None
            }
        };
        let own_programs = [
            common::app::CLI_BIN,
            common::app::DAEMON_BIN,
            common::app::DESKTOP_BIN,
            common::app::TRAY_BIN,
        ]
        .into_iter()
        .filter_map(common::paths::sibling_binary)
        .chain(std::env::current_exe().ok())
        .collect();
        let own_endpoints = vec![client::transport::endpoint::default_endpoint()
            .to_string_lossy()
            .into_owned()];
        let plugins = Arc::new(
            Plugins::new(home, builtins, sandbox.clone())
                .expect(
                    "engine::builtins() must list unique ids whose requirements exist and do not cycle",
                )
                .reserving(own_programs, own_endpoints)
                .with_host_work(host_work::processes(engine.processes().clone()))
                .with_developer(engine.config().settings().plugins.developer)
                .with_loopback(),
        );
        let engine = Arc::new(engine);
        plugins.provide(engine.clone());
        let processes = engine.processes().clone();
        process::observe(&engine, &plugins, hub.clone());
        let cancellations = Cancellations::default();
        let claims = Claims::default();
        let jobs = Jobs::new(
            engine.clone(),
            hub.clone(),
            claims.clone(),
            processes.clone(),
            plugins.clone(),
            cancellations.clone(),
        );
        Runtime {
            engine,
            plugins,
            sandbox,
            hub,
            surface,
            jobs,
            claims,
            cancellations,
            processes,
            log_path,
            started: Instant::now(),
            stop: Notify::new(),
            stop_processes: AtomicBool::new(false),
        }
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn plugins(&self) -> &Arc<Plugins> {
        &self.plugins
    }

    pub fn admitted<C: proto::Contract>(&self) -> Result<Admitted<'_>, ErrorInfo> {
        Ok(self.jobs.admitted(self.plugins.admit(C::OWNERS)?))
    }

    /// Missing when the sandbox could not start; WASM plugins then never run.
    pub fn sandbox(&self) -> Option<&Sandbox> {
        self.sandbox.as_deref()
    }

    pub fn hub(&self) -> &EventHub {
        &self.hub
    }

    pub fn surface(&self) -> &Arc<Surface> {
        &self.surface
    }

    pub fn cancellations(&self) -> &Cancellations {
        &self.cancellations
    }

    pub fn jobs(&self) -> &Jobs {
        &self.jobs
    }

    pub fn claims(&self) -> &Claims {
        &self.claims
    }

    pub fn processes(&self) -> &ProcessSupervisor {
        &self.processes
    }

    pub fn log_path(&self) -> &PathBuf {
        &self.log_path
    }

    pub fn uptime_seconds(&self) -> i64 {
        self.started.elapsed().as_secs() as i64
    }

    /// Stop on a short delay so the response being sent reaches the client
    /// before the serve loop shuts down.
    pub fn stop_soon(self: &Arc<Self>, stop_processes: bool) {
        let runtime = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            runtime
                .stop_processes
                .store(stop_processes, Ordering::SeqCst);
            runtime.stop.notify_one();
        });
    }

    /// Resolves when a stop has been requested.
    pub async fn stopped(&self) {
        self.stop.notified().await;
    }

    /// An OS-signal shutdown never stops workloads; only an explicit
    /// `daemon.stop` with `stop_processes` does.
    pub async fn shutdown_workloads(&self) {
        self.plugins.stop_commands();
        if self.stop_processes.load(Ordering::SeqCst) {
            self.processes.stop_all_and_wait().await;
        }
    }
}
