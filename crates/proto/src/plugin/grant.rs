use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::choice::Choice;
use super::registry::PluginInfo;
use crate::change::Scope;
use crate::contract::Contract;
use crate::warning::WarningInfo;

/// `Unrestricted` runs native code or deletes data.
#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    #[default]
    Sandboxed,
    Unrestricted,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ScopeKind {
    #[default]
    Hosts,
    Paths,
    Endpoints,
    Programs,
    Jvm,
    /// Chosen by the user at approval, never written in the manifest.
    Entries,
}

impl std::fmt::Display for ScopeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ScopeKind::Hosts => "hosts",
            ScopeKind::Paths => "paths",
            ScopeKind::Endpoints => "endpoints",
            ScopeKind::Programs => "programs",
            ScopeKind::Jvm => "jvm",
            ScopeKind::Entries => "entries",
        })
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Program {
    pub path: String,
    pub args: Vec<String>,
    pub sha256: String,
    /// May run the game through itself, and so sees the session's account token.
    pub wrapper: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PermissionScope {
    pub kind: ScopeKind,
    pub values: Vec<String>,
    /// For `hosts`: those that may serve a body nothing verifies.
    pub unhashed: Vec<String>,
    pub programs: Vec<Program>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct GrantedPermission {
    pub permission: String,
    pub tier: Tier,
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<PermissionScope>,
    /// Arrives declined.
    pub optional: bool,
    pub entries: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct GrantedSchedule {
    pub id: String,
    /// As the manifest wrote it: `30m`, `6h` or `1d`.
    pub every: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Dependency {
    pub id: String,
    pub range: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct Grant {
    pub permissions: Vec<GrantedPermission>,
    pub contributes: Vec<String>,
    pub requires: Vec<String>,
    pub dependencies: Vec<Dependency>,
    pub schedules: Vec<GrantedSchedule>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct SignerInfo {
    pub repository: String,
    /// SHA-256 of the author's public key, in hex.
    pub fingerprint: String,
    pub official: bool,
}

/// `plan` lists, in install order, every plugin the install would bring because
/// this one needs it; `approval_digest` covers them all.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct Inspection {
    pub id: String,
    pub name: String,
    pub version: String,
    pub grant: Grant,
    pub warnings: Vec<WarningInfo>,
    pub plan: Vec<Inspection>,
    /// Absent for a package read from a directory, which nothing signs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer: Option<SignerInfo>,
    pub approval_digest: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginPackage {
    /// A directory holding `plugin.toml` and `plugin.wasm`.
    pub path: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginInstallParams {
    pub path: String,
    pub approval_digest: String,
    pub choice: Choice,
}

/// Nothing is installed or run.
pub struct PluginInspect;
impl Contract for PluginInspect {
    const CHANNEL: &'static str = "plugin.inspect";
    const TIMEOUT: Duration = Duration::from_secs(60);
    type Params = PluginPackage;
    type Result = Inspection;
}

/// Refused unless the package still derives the approved digest.
pub struct PluginInstall;
impl Contract for PluginInstall {
    const CHANNEL: &'static str = "plugin.install";
    const TIMEOUT: Duration = Duration::from_secs(60);
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginInstallParams;
    type Result = PluginInfo;
}
