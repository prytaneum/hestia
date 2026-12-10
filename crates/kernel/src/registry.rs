use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use proto::error::IoOp;
use proto::plugin::{PluginInfo, PluginKind, PluginSource, PluginState};
use serde::{Deserialize, Serialize};

use crate::builtin::Builtin;
use crate::commands::CommandDecl;
use crate::error::PluginError;
use crate::grant::{Reserved, Table};
use crate::icon::Icon;
use crate::install::{sandbox_root, Store};
use crate::manifest::{is_plain, SUMMARY_MAX};
use crate::runtime::Sandbox;
use crate::trust::{policy, Indexes, PolicyFor, Repositories, Signer, OFFICIAL_KEYS};
use common::schema::{self, Document};
use guests::Guest;
use listing::Accepted;
pub use listing::ListedFile;
pub use providers::{Provider, Providers};
pub use running::Admission;
use running::Running;

mod about;
mod badge;
mod bridge;
mod calls;
mod catalogue;
mod console;
mod dependencies;
mod events;
pub(crate) use events::{topic, Hook, Point};
mod guests;
mod listing;
mod permissions;
mod providers;
mod releases;
mod running;
mod schedules;
mod ui;
mod watch;
pub use watch::UiSubscription;

const FILE: &str = "plugins.json";

#[derive(Serialize, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Saved {
    disabled: Vec<String>,
}

impl Document for Saved {
    const NAME: &'static str = FILE;
}

enum Kind {
    Builtin(Arc<dyn Builtin>),
    Guest(Arc<Guest>),
}

struct Slot {
    kind: Kind,
    state: PluginState,
}

impl Slot {
    fn builtin(plugin: Arc<dyn Builtin>) -> Self {
        Slot {
            kind: Kind::Builtin(plugin),
            state: PluginState::Disabled,
        }
    }

    fn id(&self) -> &str {
        match &self.kind {
            Kind::Builtin(plugin) => plugin.descriptor().id,
            Kind::Guest(guest) => &guest.id,
        }
    }

    fn needs(&self, plugin: &Slot) -> bool {
        match (&self.kind, &plugin.kind) {
            (Kind::Guest(guest), Kind::Builtin(builtin)) => {
                let descriptor = builtin.descriptor();
                guest.dependencies.iter().any(|d| d.id == descriptor.id)
                    || descriptor
                        .provides
                        .is_some_and(|package| guest.requires.iter().any(|p| p == package))
            }
            (Kind::Guest(guest), Kind::Guest(needed)) => {
                guest.dependencies.iter().any(|d| d.id == needed.id)
            }
            _ => self.requires().contains(&plugin.id()),
        }
    }

    fn requires(&self) -> &'static [&'static str] {
        match &self.kind {
            Kind::Builtin(plugin) => plugin.descriptor().requires,
            Kind::Guest(_) => &[],
        }
    }

    fn start(&self) -> anyhow::Result<()> {
        match &self.kind {
            Kind::Builtin(plugin) => plugin.enable(),
            Kind::Guest(_) => anyhow::bail!("a WASM plugin starts through its init"),
        }
    }

    fn stop(&self) {
        if let Kind::Builtin(plugin) = &self.kind {
            plugin.disable();
        }
    }
}

pub struct Plugins {
    path: PathBuf,
    slots: Mutex<Vec<Slot>>,
    changes: tokio::sync::Mutex<()>,
    sandbox: Option<Arc<Sandbox>>,
    table: Table,
    store: Store,
    reserved: Arc<Reserved>,
    repositories: Repositories,
    indexes: Indexes,
    official: Vec<Signer>,
    policy_for: PolicyFor,
    accepted: Mutex<HashMap<String, Arc<Accepted>>>,
    loopback: bool,
    developer: Arc<AtomicBool>,
    console: Arc<console::Console>,
    running: Arc<Running>,
    host_work: HostWork,
    hosted: OnceLock<providers::Hosted>,
    watching: Mutex<Vec<watch::Watch>>,
    watch_ids: AtomicU64,
}

/// Runs under the registry lock, so it answers from memory and never reaches the registry.
pub type HostWork = Arc<dyn Fn(&str) -> bool + Send + Sync>;

impl Plugins {
    /// Without a `sandbox`, WASM plugins are listed and never run.
    pub fn new(
        data_home: &Path,
        builtins: Vec<Arc<dyn Builtin>>,
        sandbox: Option<Arc<Sandbox>>,
    ) -> Result<Self, PluginError> {
        let path = data_home.join(FILE);
        let ordered = order(builtins)?;
        let mut table = crate::grant::kernel_table();
        let packages = crate::grant::tables::built_in();
        for plugin in &ordered {
            let descriptor = plugin.descriptor();
            let invalid =
                |reason: String| PluginError::Invalid(format!("'{}' {reason}", descriptor.id));
            if descriptor.provides.is_some_and(is_platform) {
                return Err(invalid("provides a package the host provides".into()));
            }
            if !descriptor.summary.is_empty() && !is_plain(descriptor.summary, SUMMARY_MAX) {
                return Err(invalid("has a summary a plugin could not have".into()));
            }
            if descriptor.readme.len() as u64 > crate::readme::MAX_BYTES {
                return Err(invalid("has a readme larger than a plugin's".into()));
            }
            if let Some(icon) = descriptor.icon {
                Icon::new(icon.to_vec()).map_err(|error| invalid(error.to_string()))?;
            }
            if let Some(package) = descriptor.provides {
                let (_, provided) = packages
                    .iter()
                    .find(|(name, _)| *name == package)
                    .ok_or_else(|| invalid(format!("provides {package} without its table")))?;
                table.merge(package, provided.clone()).map_err(invalid)?;
            }
        }
        let official = OFFICIAL_KEYS
            .iter()
            .map(|key| Signer::parse(key))
            .collect::<Result<_, _>>()?;
        let disabled = disabled_ids(&path).map_err(PluginError::Load)?;
        let mut slots: Vec<Slot> = ordered.into_iter().map(Slot::builtin).collect();
        for index in 0..slots.len() {
            if disabled.contains(slots[index].id()) {
                continue;
            }
            if let Err(error) = enable_at_start_up(&mut slots, index) {
                tracing::warn!(%error, "built-in plugin did not start");
            }
        }
        let developer = sandbox
            .as_ref()
            .map_or_else(Arc::default, |sandbox| sandbox.developer_flag());
        Ok(Plugins {
            path,
            slots: Mutex::new(slots),
            changes: tokio::sync::Mutex::new(()),
            sandbox,
            table,
            store: Store::new(data_home),
            reserved: Arc::new(Reserved {
                directories: vec![sandbox_root(data_home)],
                ..Reserved::default()
            }),
            repositories: Repositories::new(data_home),
            indexes: Indexes::new(data_home),
            official,
            policy_for: policy,
            accepted: Mutex::default(),
            loopback: false,
            developer,
            console: Arc::default(),
            running: Running::new(),
            host_work: Arc::new(|_| false),
            hosted: OnceLock::new(),
            watching: Mutex::default(),
            watch_ids: AtomicU64::new(0),
        })
    }

    /// Programs and endpoints no plugin may be granted. The rest of the data home, such as
    /// its Java runtimes, can be.
    pub fn reserving(mut self, programs: Vec<PathBuf>, endpoints: Vec<String>) -> Self {
        if let Some(sandbox) = &self.sandbox {
            sandbox.reserve_endpoints(endpoints.clone());
        }
        let reserved = Arc::make_mut(&mut self.reserved);
        reserved.programs = programs;
        reserved.endpoints = endpoints;
        self
    }

    pub fn with_host_work(mut self, host_work: HostWork) -> Self {
        self.host_work = host_work;
        self
    }

    pub fn with_developer(self, on: bool) -> Self {
        self.developer
            .store(on, std::sync::atomic::Ordering::Relaxed);
        self
    }

    #[cfg(feature = "probe")]
    pub fn with_official_keys(mut self, keys: &[&str]) -> Result<Self, PluginError> {
        self.official = keys
            .iter()
            .map(|key| Signer::parse(key))
            .collect::<Result<_, _>>()?;
        Ok(self)
    }

    /// Reaches repositories over plain-http loopback. A no-op unless the `loopback` feature is
    /// on, so a normal build never reaches plain http.
    #[cfg(feature = "loopback")]
    pub fn with_loopback(mut self) -> Self {
        self.policy_for = crate::trust::loopback;
        self.loopback = true;
        self
    }

    #[cfg(not(feature = "loopback"))]
    pub fn with_loopback(self) -> Self {
        self
    }

    pub fn table(&self) -> &Table {
        &self.table
    }

    pub fn list(&self) -> Vec<PluginInfo> {
        self.slots().iter().map(info).collect()
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.state_of(id) == Some(PluginState::Enabled)
    }

    fn state_of(&self, id: &str) -> Option<PluginState> {
        self.slots()
            .iter()
            .find(|slot| slot.id() == id)
            .map(|slot| slot.state)
    }

    /// Every owner must be enabled and counts as running until the admission and its clones
    /// drop. Check and count are one step under the lock `disable` holds, so a start cannot
    /// slip past a disable. A refusal names the first owner that is not enabled.
    pub fn admit(&self, owners: &[&str]) -> Result<Admission, PluginError> {
        let slots = self.slots();
        if let Some(off) = owners.iter().find(|id| {
            !slots
                .iter()
                .any(|slot| slot.id() == **id && slot.state == PluginState::Enabled)
        }) {
            return Err(PluginError::NotEnabled((*off).to_string()));
        }
        Ok(Admission::new(
            owners.iter().map(|id| self.running.enter(id)).collect(),
        ))
    }

    /// A WASM plugin that reaches its trap limit stays disabled across restarts.
    pub async fn enable(&self, id: &str) -> Result<PluginInfo, PluginError> {
        let _changing = self.changing().await;
        let guest = {
            let slots = self.slots();
            match &slots[find(&slots, id)?].kind {
                Kind::Guest(guest) => Some(guest.clone()),
                Kind::Builtin(_) => None,
            }
        };
        match guest {
            Some(guest) => {
                if !self.is_enabled(id) {
                    for needed in self.needed_by(&guest) {
                        if !self.is_enabled(&needed.id) {
                            self.start_guest(&needed).await?;
                            self.start_schedules(&needed, common::now_unix().max(0) as u64);
                        }
                    }
                    self.start_guest(&guest).await?;
                    self.start_schedules(&guest, common::now_unix().max(0) as u64);
                }
                let slots = self.slots();
                Ok(info(&slots[find(&slots, id)?]))
            }
            None => self.enable_builtin(id),
        }
    }

    fn enable_builtin(&self, id: &str) -> Result<PluginInfo, PluginError> {
        let mut slots = self.slots();
        let index = find(&slots, id)?;
        let outcome = enable_with_requirements(&mut slots, index);
        let saved = self.save(&slots);
        outcome?;
        saved?;
        tracing::info!(plugin = id, "plugin enabled");
        Ok(info(&slots[index]))
    }

    /// Refused, changing nothing, while an enabled plugin requires it or any plugin it would
    /// stop has work running. With `cascade` the enabled dependents are disabled first.
    pub async fn disable(&self, id: &str, cascade: bool) -> Result<PluginInfo, PluginError> {
        let _changing = self.changing().await;
        let (disabled, guests) = self.stop_slots(id, cascade)?;
        for id in guests {
            self.reset_ui(&id, None).await;
            self.keep_badges(&id, Vec::new()).await;
        }
        Ok(disabled)
    }

    fn stop_slots(
        &self,
        id: &str,
        cascade: bool,
    ) -> Result<(PluginInfo, Vec<String>), PluginError> {
        let mut slots = self.slots();
        let index = find(&slots, id)?;
        if slots[index].state == PluginState::Disabled {
            return Ok((info(&slots[index]), Vec::new()));
        }
        let mut stopping = Vec::new();
        if slots[index].state == PluginState::Enabled {
            stopping = enabled_dependents(&slots, index);
            if !stopping.is_empty() && !cascade {
                return Err(PluginError::Required {
                    plugin: id.to_string(),
                    dependents: stopping
                        .iter()
                        .map(|i| slots[*i].id().to_string())
                        .collect(),
                });
            }
            stopping.push(index);
            let has_work =
                |i: &usize| self.running.any(slots[*i].id()) || (self.host_work)(slots[*i].id());
            if let Some(found) = stopping.iter().find(|i| has_work(i)) {
                return Err(PluginError::Busy(slots[*found].id().to_string()));
            }
        } else {
            stopping.push(index);
        }
        self.save_stopping(&slots, &stopping)?;
        let mut guests = Vec::new();
        for stopped in stopping {
            if slots[stopped].state == PluginState::Enabled {
                slots[stopped].stop();
            }
            slots[stopped].state = PluginState::Disabled;
            if matches!(slots[stopped].kind, Kind::Guest(_)) {
                guests.push(slots[stopped].id().to_owned());
            }
            tracing::info!(plugin = slots[stopped].id(), "plugin disabled");
        }
        Ok((info(&slots[index]), guests))
    }

    async fn changing(&self) -> Changing<'_> {
        Changing {
            plugins: self,
            _held: self.changes.lock().await,
        }
    }

    fn slots(&self) -> MutexGuard<'_, Vec<Slot>> {
        self.slots.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The installed plugins `wanted` picks, listed with the slots unlocked.
    fn guests(&self, wanted: impl Fn(&Guest, PluginState) -> bool) -> Vec<Arc<Guest>> {
        self.slots()
            .iter()
            .filter_map(|slot| match &slot.kind {
                Kind::Guest(guest) if wanted(guest, slot.state) => Some(guest.clone()),
                _ => None,
            })
            .collect()
    }

    fn save(&self, slots: &[Slot]) -> Result<(), PluginError> {
        self.save_stopping(slots, &[])
    }

    fn save_stopping(&self, slots: &[Slot], stopping: &[usize]) -> Result<(), PluginError> {
        let disabled = slots
            .iter()
            .enumerate()
            .filter(|(i, slot)| slot.state == PluginState::Disabled || stopping.contains(i))
            .map(|(_, slot)| slot.id().to_string())
            .collect();
        schema::save(&self.path, &Saved { disabled }).map_err(PluginError::Save)
    }
}

/// Runs file work off the async threads.
async fn blocking<T: Send + 'static>(
    operation: IoOp,
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<T, PluginError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| PluginError::io(operation, error))
}

struct Changing<'a> {
    plugins: &'a Plugins,
    _held: tokio::sync::MutexGuard<'a, ()>,
}

impl Drop for Changing<'_> {
    fn drop(&mut self) {
        self.plugins.sync_providers();
    }
}

pub(crate) fn is_platform(package: &str) -> bool {
    package == crate::grant::tables::game::PACKAGE
}

fn disabled_ids(path: &Path) -> Result<HashSet<String>, schema::SchemaError> {
    Ok(schema::try_load::<Saved>(path)?
        .map(|saved| saved.disabled.into_iter().collect())
        .unwrap_or_default())
}

fn info(slot: &Slot) -> PluginInfo {
    match &slot.kind {
        Kind::Builtin(plugin) => {
            let descriptor = plugin.descriptor();
            PluginInfo {
                id: descriptor.id.to_string(),
                name: descriptor.name.to_string(),
                kind: PluginKind::Builtin,
                source: PluginSource::Builtin,
                version: common::app::VERSION.to_string(),
                state: slot.state,
                provides: descriptor.provides.map(str::to_string),
                requires: descriptor
                    .requires
                    .iter()
                    .map(|id| id.to_string())
                    .collect(),
                commands: Vec::new(),
                contributes: Default::default(),
                optional: Vec::new(),
                entries: None,
                summary: (!descriptor.summary.is_empty()).then(|| descriptor.summary.to_string()),
                has_icon: descriptor.icon.is_some(),
                has_readme: !descriptor.readme.is_empty(),
            }
        }
        Kind::Guest(guest) => PluginInfo {
            id: guest.id.clone(),
            name: guest.name.clone(),
            kind: PluginKind::Wasm,
            source: guest.source.public(),
            version: guest.version.clone(),
            state: slot.state,
            provides: None,
            requires: guest.needs(),
            commands: guest.commands.iter().map(CommandDecl::spec).collect(),
            contributes: guest.contributes.clone(),
            optional: guest.optional.clone(),
            entries: guest.scoped.then(|| guest.entries.get()),
            summary: guest.summary.clone(),
            has_icon: guest.has_icon,
            has_readme: guest.has_readme,
        },
    }
}

fn enabled_dependents(slots: &[Slot], target: usize) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    let mut frontier = vec![target];
    while let Some(needed) = frontier.pop() {
        for (index, slot) in slots.iter().enumerate() {
            if index != target
                && slot.state == PluginState::Enabled
                && !found.contains(&index)
                && slot.needs(&slots[needed])
            {
                found.push(index);
                frontier.push(index);
            }
        }
    }
    let mut ordered = Vec::with_capacity(found.len());
    while !found.is_empty() {
        let next = found
            .iter()
            .position(|&i| !found.iter().any(|&j| j != i && slots[j].needs(&slots[i])))
            .unwrap_or(0);
        ordered.push(found.remove(next));
    }
    ordered
}

fn find(slots: &[Slot], id: &str) -> Result<usize, PluginError> {
    slots
        .iter()
        .position(|slot| slot.id() == id)
        .ok_or_else(|| PluginError::NotFound(id.to_string()))
}

fn enable_at_start_up(slots: &mut [Slot], index: usize) -> Result<(), PluginError> {
    for required in slots[index].requires() {
        let required_index = find(slots, required)?;
        if slots[required_index].state != PluginState::Enabled {
            tracing::warn!(
                plugin = slots[index].id(),
                requirement = required,
                "requirement is not enabled"
            );
            slots[index].state = PluginState::Failed;
            return Ok(());
        }
    }
    enable_with_requirements(slots, index)
}

fn enable_with_requirements(slots: &mut [Slot], index: usize) -> Result<(), PluginError> {
    if slots[index].state == PluginState::Enabled {
        return Ok(());
    }
    let id = slots[index].id().to_string();
    for required in slots[index].requires() {
        let required_index = find(slots, required)?;
        if let Err(error) = enable_with_requirements(slots, required_index) {
            slots[index].state = PluginState::Failed;
            return Err(error);
        }
    }
    match slots[index].start() {
        Ok(()) => {
            slots[index].state = PluginState::Enabled;
            Ok(())
        }
        Err(source) => {
            slots[index].state = PluginState::Failed;
            Err(PluginError::Failed { plugin: id, source })
        }
    }
}

fn order(builtins: Vec<Arc<dyn Builtin>>) -> Result<Vec<Arc<dyn Builtin>>, PluginError> {
    let mut seen = HashSet::new();
    for plugin in &builtins {
        let id = plugin.descriptor().id;
        if !seen.insert(id) {
            return Err(PluginError::Invalid(format!("duplicate id '{id}'")));
        }
    }
    for plugin in &builtins {
        let descriptor = plugin.descriptor();
        if let Some(unknown) = descriptor.requires.iter().find(|id| !seen.contains(*id)) {
            return Err(PluginError::Invalid(format!(
                "'{}' requires unknown '{unknown}'",
                descriptor.id
            )));
        }
    }
    let mut remaining = builtins;
    let mut ordered: Vec<Arc<dyn Builtin>> = Vec::with_capacity(remaining.len());
    while !remaining.is_empty() {
        let placed: HashSet<&str> = ordered.iter().map(|p| p.descriptor().id).collect();
        let Some(next) = remaining.iter().position(|plugin| {
            plugin
                .descriptor()
                .requires
                .iter()
                .all(|required| placed.contains(required))
        }) else {
            return Err(PluginError::Invalid("requirement cycle".into()));
        };
        ordered.push(remaining.remove(next));
    }
    Ok(ordered)
}
