use std::collections::HashSet;
use std::sync::Arc;

use proto::plugin::{PluginInfo, PluginState};

use super::{find, info, is_platform, Plugins, Slot};
use crate::builtin::Builtin;
use crate::error::PluginError;
use kernel::grant::{self, tables};
use kernel::manifest::{is_plain, SUMMARY_MAX};
use kernel::{Icon, Table};

/// Requirements come before what requires them.
pub(super) fn order(builtins: Vec<Arc<dyn Builtin>>) -> Result<Vec<Arc<dyn Builtin>>, PluginError> {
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

/// The kernel's table with the package of each built-in merged in, refusing a descriptor the
/// registry cannot list.
pub(super) fn table(builtins: &[Arc<dyn Builtin>]) -> Result<Table, PluginError> {
    let mut table = grant::kernel_table();
    let packages = tables::built_in();
    for plugin in builtins {
        let descriptor = plugin.descriptor();
        let invalid =
            |reason: String| PluginError::Invalid(format!("'{}' {reason}", descriptor.id));
        if descriptor.provides.is_some_and(is_platform) {
            return Err(invalid("provides a package the host provides".into()));
        }
        if !descriptor.summary.is_empty() && !is_plain(descriptor.summary, SUMMARY_MAX) {
            return Err(invalid("has a summary a plugin could not have".into()));
        }
        if descriptor.readme.len() as u64 > kernel::package::readme::MAX_BYTES {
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
    Ok(table)
}

/// A slot for each of the `ordered` built-ins, enabled unless the user turned it off.
pub(super) fn start(ordered: Vec<Arc<dyn Builtin>>, disabled: &HashSet<String>) -> Vec<Slot> {
    let mut slots: Vec<Slot> = ordered.into_iter().map(Slot::builtin).collect();
    for index in 0..slots.len() {
        if disabled.contains(slots[index].id()) {
            continue;
        }
        if let Err(error) = enable_at_start_up(&mut slots, index) {
            tracing::warn!(%error, "built-in plugin did not start");
        }
    }
    slots
}

impl Plugins {
    pub(super) fn enable_builtin(&self, id: &str) -> Result<PluginInfo, PluginError> {
        let mut slots = self.slots();
        let index = find(&slots, id)?;
        let outcome = enable_with_requirements(&mut slots, index);
        let saved = self.save(&slots);
        outcome?;
        saved?;
        tracing::info!(plugin = id, "plugin enabled");
        Ok(info(&slots[index]))
    }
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
