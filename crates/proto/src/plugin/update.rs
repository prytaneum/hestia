use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::grant::{Dependency, GrantedPermission, GrantedSchedule, Inspection};
use super::registry::{PluginInfo, PluginTarget};
use crate::change::Scope;
use crate::contract::{Contract, Empty};

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUpdate {
    pub id: String,
    pub repository: String,
    pub installed: String,
    pub available: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct RepositoryFailure {
    pub repository: String,
    pub detail: String,
}

/// Disabled, and never starts again.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginRevoked {
    pub id: String,
    pub version: String,
    pub repository: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUpdatesResult {
    pub updates: Vec<PluginUpdate>,
    pub revoked: Vec<PluginRevoked>,
    pub failed: Vec<RepositoryFailure>,
}

/// A revoked installed version is disabled on the way. Repositories are fetched
/// together, each within its own time cap.
pub struct PluginUpdates;
impl Contract for PluginUpdates {
    const CHANNEL: &'static str = "plugin.updates";
    const TIMEOUT: Duration = Duration::from_secs(5 * 60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = Empty;
    type Result = PluginUpdatesResult;
}

/// What an update asks beyond the approved grant. Everything but `new_optional` widens it.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct GrantAdditions {
    /// A new required permission; one no longer optional, with its whole scope; or one
    /// whose scope gained values, with only the gained values in `scope`.
    pub permissions: Vec<GrantedPermission>,
    pub requires: Vec<String>,
    pub dependencies: Vec<Dependency>,
    pub contributes: Vec<String>,
    /// New, or running more often than approved.
    pub schedules: Vec<GrantedSchedule>,
    /// New optional permissions arrive declined and do not widen.
    pub new_optional: Vec<GrantedPermission>,
}

impl GrantAdditions {
    pub fn widens(&self) -> bool {
        !(self.permissions.is_empty()
            && self.requires.is_empty()
            && self.dependencies.is_empty()
            && self.contributes.is_empty()
            && self.schedules.is_empty())
    }
}

/// `widened`: it asks for more than the user approved (`added`, or members the plan
/// brings), so it is never applied without the shown digest.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct UpdateInspection {
    pub installed: String,
    pub inspection: Inspection,
    pub widened: bool,
    pub added: GrantAdditions,
}

pub struct PluginUpdateInspect;
impl Contract for PluginUpdateInspect {
    const CHANNEL: &'static str = "plugin.update.inspect";
    const TIMEOUT: Duration = Duration::from_secs(5 * 60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginTarget;
    type Result = UpdateInspection;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginUpdateApplyParams {
    pub id: String,
    pub approval_digest: String,
    /// Omitted, the scope stays as it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entries: Option<super::EntryScope>,
}

/// Refused unless the update still derives the approved digest; a version that
/// fails to load is rolled back. An optional permission stays granted only while
/// the update keeps it optional with no wider scope; a new one arrives declined.
pub struct PluginUpdateApply;
impl Contract for PluginUpdateApply {
    const CHANNEL: &'static str = "plugin.update";
    const TIMEOUT: Duration = Duration::from_secs(5 * 60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginUpdateApplyParams;
    type Result = PluginInfo;
}
