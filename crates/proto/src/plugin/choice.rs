use serde::{Deserialize, Serialize};

use std::time::Duration;

use super::registry::PluginInfo;
use crate::change::Scope;
use crate::contract::Contract;

/// `ids` is empty when `all` is set.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryScope {
    pub all: bool,
    pub ids: Vec<String>,
}

impl EntryScope {
    pub const MAX_IDS: usize = 256;

    pub fn normalised(mut self) -> Self {
        match self.all {
            true => self.ids.clear(),
            false => {
                let mut seen = std::collections::HashSet::new();
                self.ids.retain(|id| seen.insert(id.clone()));
            }
        }
        self
    }

    pub fn allows(&self, id: &str) -> bool {
        self.all || self.ids.iter().any(|held| held == id)
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Choice {
    pub optional: Vec<String>,
    pub entries: EntryScope,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginPermissionParams {
    pub id: String,
    pub permission: String,
    pub granted: bool,
}

/// A revoke halts the plugin's running commands; a grant is refused while it has
/// work running. A call already in flight keeps the link it began with.
pub struct PluginPermission;
impl Contract for PluginPermission {
    const CHANNEL: &'static str = "plugin.permission";
    const TIMEOUT: Duration = Duration::from_secs(60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginPermissionParams;
    type Result = PluginInfo;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginEntriesParams {
    pub id: String,
    /// Entries by id or name; the daemon resolves them to ids.
    pub entries: EntryScope,
}

/// Replaces the scope, from the next call. A person's choice, never a plugin's.
pub struct PluginEntries;
impl Contract for PluginEntries {
    const CHANNEL: &'static str = "plugin.entries";
    const TIMEOUT: Duration = Duration::from_secs(60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginEntriesParams;
    type Result = PluginInfo;
}
