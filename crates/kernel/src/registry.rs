use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use proto::plugin::{PluginInfo, PluginKind, PluginSource, PluginState};
use serde::{Deserialize, Serialize};

use crate::builtin::Builtin;
use crate::commands::CommandDecl;
use crate::error::PluginError;
use crate::grant::{Reserved, Table};
use crate::install::{sandbox_root, Store};
use crate::runtime::Sandbox;
use crate::trust::{policy, PolicyFor, Repositories, Signer, OFFICIAL_KEYS};
use common::schema::{self, Document};
use guests::Guest;
pub use providers::{Provider, Providers};
pub use running::Admission;
use running::Running;

mod calls;
mod dependencies;
#[cfg(feature = "probe")]
mod events;
#[cfg(feature = "probe")]
pub(crate) use events::{Hook, Point};
mod guests;
mod permissions;
mod providers;
mod releases;
mod running;
mod schedules;

const FILE: &str = "plugins.json";

/// Only the disabled ids are kept, so a built-in added by an update starts
/// enabled.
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

    /// Whether this plugin, enabled, needs `plugin`: a built-in by its id, a
    /// WASM plugin by the package `plugin` provides, or by the id it declares in
    /// `[dependencies]`, a built-in's included.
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

/// Every plugin: built-ins in dependency order, then installed WASM plugins.
pub struct Plugins {
    path: PathBuf,
    slots: Mutex<Vec<Slot>>,
    /// Held across every enable, disable, install and removal, `init` included,
    /// so none of them observes another half done. `slots` is only ever held
    /// briefly inside it.
    changes: tokio::sync::Mutex<()>,
    sandbox: Option<Arc<Sandbox>>,
    table: Table,
    store: Store,
    reserved: Arc<Reserved>,
    repositories: Repositories,
    official: Vec<Signer>,
    policy_for: PolicyFor,
    /// Whether a plugin installed from a directory may run. Changed only by
    /// [`Plugins::set_developer`], under `changes`.
    developer: Arc<AtomicBool>,
    running: Arc<Running>,
    host_work: HostWork,
    hosted: OnceLock<providers::Hosted>,
}

/// Whether the host has work for a plugin that the registry cannot count, such
/// as a process that outlives the daemon. It runs under the registry lock, so
/// it answers from memory and never reaches the registry.
pub type HostWork = Arc<dyn Fn(&str) -> bool + Send + Sync>;

impl Plugins {
    /// Orders `builtins` by their requirements and enables each one the user
    /// has not disabled. The registry keeps its state in `data_home`, and
    /// refuses programs under its `sandbox/` directory.
    ///
    /// WASM plugins load through `sandbox` once [`Plugins::restore`] runs;
    /// without one they are listed and never run.
    pub fn new(
        data_home: &Path,
        builtins: Vec<Arc<dyn Builtin>>,
        sandbox: Option<Arc<Sandbox>>,
    ) -> Result<Self, PluginError> {
        let path = data_home.join(FILE);
        let ordered = order(builtins)?;
        let mut table = crate::grant::kernel_table();
        for plugin in &ordered {
            let descriptor = plugin.descriptor();
            let invalid =
                |reason: String| PluginError::Invalid(format!("'{}' {reason}", descriptor.id));
            if descriptor.provides.is_some_and(is_platform) {
                return Err(invalid("provides a package the host provides".into()));
            }
            match (descriptor.provides, plugin.table()) {
                (Some(package), Some(provided)) => {
                    table.merge(package, provided).map_err(invalid)?;
                }
                (None, None) => {}
                (Some(package), None) => {
                    return Err(invalid(format!("provides {package} without its table")))
                }
                (None, Some(_)) => {
                    return Err(invalid("has a table but provides no package".into()))
                }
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
            official,
            policy_for: policy,
            developer,
            running: Running::new(),
            host_work: Arc::new(|_| false),
            hosted: OnceLock::new(),
        })
    }

    /// Adds what no plugin may be granted because it is Hestia's own: its
    /// binaries and its daemon's endpoints. The plugins' sandbox directories are reserved
    /// already; the rest of the data home, such as its Java runtimes, can be granted.
    pub fn reserving(mut self, programs: Vec<PathBuf>, endpoints: Vec<String>) -> Self {
        if let Some(sandbox) = &self.sandbox {
            sandbox.reserve_endpoints(endpoints.clone());
        }
        let reserved = Arc::make_mut(&mut self.reserved);
        reserved.programs = programs;
        reserved.endpoints = endpoints;
        self
    }

    /// Asks the host whether a plugin has work the registry does not count,
    /// before every disable.
    pub fn with_host_work(mut self, host_work: HostWork) -> Self {
        self.host_work = host_work;
        self
    }

    /// Whether a plugin installed from a directory may run from the start.
    /// Later changes go through [`Plugins::set_developer`].
    pub fn with_developer(self, on: bool) -> Self {
        self.developer
            .store(on, std::sync::atomic::Ordering::Relaxed);
        self
    }

    /// Replaces the keys that stand for Hestia, which no repository may pin.
    #[cfg(feature = "probe")]
    pub fn with_official_keys(mut self, keys: &[&str]) -> Result<Self, PluginError> {
        self.official = keys
            .iter()
            .map(|key| Signer::parse(key))
            .collect::<Result<_, _>>()?;
        Ok(self)
    }

    /// Reaches repositories over plain-http loopback, for tests that serve their
    /// files locally.
    #[cfg(feature = "loopback")]
    pub fn with_loopback(mut self) -> Self {
        self.policy_for = crate::trust::loopback;
        self
    }

    /// Every package's interfaces and permissions: the kernel's and those of
    /// the built-ins.
    pub fn table(&self) -> &Table {
        &self.table
    }

    pub fn list(&self) -> Vec<PluginInfo> {
        self.slots().iter().map(info).collect()
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.slots()
            .iter()
            .any(|slot| slot.id() == id && slot.state == PluginState::Enabled)
    }

    /// Admits one call or job of `owners`: every owner must be enabled, and
    /// each counts as running until the returned admission and its clones drop.
    /// The check and the count are one step under the registry lock that
    /// `disable` also holds, so a start cannot slip past a disable. A refusal
    /// names the first owner that is not enabled.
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

    /// Enables the plugin after everything it requires. A WASM plugin runs its
    /// `init`; one that reaches its trap limit stays disabled across restarts.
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

    /// Refused while an enabled plugin requires it, which the error names, or
    /// while any plugin it would stop (it, or with `cascade` its enabled
    /// dependents) has work running. A refusal changes nothing. With `cascade`
    /// the enabled plugins that need it, and those that need them, are disabled
    /// first.
    pub async fn disable(&self, id: &str, cascade: bool) -> Result<PluginInfo, PluginError> {
        let _changing = self.changing().await;
        let mut slots = self.slots();
        let index = find(&slots, id)?;
        if slots[index].state == PluginState::Disabled {
            return Ok(info(&slots[index]));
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
        for stopped in stopping {
            if slots[stopped].state == PluginState::Enabled {
                slots[stopped].stop();
            }
            slots[stopped].state = PluginState::Disabled;
            tracing::info!(plugin = slots[stopped].id(), "plugin disabled");
        }
        Ok(info(&slots[index]))
    }

    /// Waits for every other change to end. When the change ends, the providers
    /// the plugins offer are told what it altered.
    async fn changing(&self) -> Changing<'_> {
        Changing {
            plugins: self,
            _held: self.changes.lock().await,
        }
    }

    fn slots(&self) -> MutexGuard<'_, Vec<Slot>> {
        self.slots.lock().unwrap_or_else(|e| e.into_inner())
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

struct Changing<'a> {
    plugins: &'a Plugins,
    _held: tokio::sync::MutexGuard<'a, ()>,
}

impl Drop for Changing<'_> {
    fn drop(&mut self) {
        self.plugins.sync_providers();
    }
}

/// Whether the host itself provides `package`: an import of it is always
/// satisfied, and nothing can disable it.
pub(crate) fn is_platform(package: &str) -> bool {
    package == crate::grant::game::PACKAGE
}

/// The ids the user turned off. A file that cannot be read fails rather than
/// reading as empty, which would start every disabled plugin again and let the
/// next save replace the list.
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
                optional: Vec::new(),
                entries: None,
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
            optional: guest.optional.clone(),
            entries: guest.scoped.then(|| guest.entries.get()),
        },
    }
}

/// The enabled plugins that need `target`, directly or through each other, in
/// the order to stop them: each before what it needs.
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

/// Start-up enables only what the user left on, and never a requirement they
/// turned off: a plugin whose requirement is not enabled stays failed. Not
/// persisted, so it recovers once the requirement is enabled and the plugin is
/// enabled again.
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

/// Requirements come first in `slots`, so recursing into them enables in
/// dependency order. A requirement that fails leaves the dependent failed too.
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
