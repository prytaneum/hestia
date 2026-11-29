use serde::{Deserialize, Serialize};

use crate::change::Scope;
use crate::contract::{Contract, Empty};

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    #[default]
    Builtin,
    Wasm,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PluginSource {
    #[default]
    Builtin,
    Dev,
    Repository,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PluginState {
    #[default]
    Enabled,
    Disabled,
    Failed,
    MissingDependency,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub kind: PluginKind,
    pub source: PluginSource,
    pub version: String,
    pub state: PluginState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provides: Option<String>,
    /// For a WASM plugin: its `[dependencies]` and the built-ins that provide the packages it imports.
    pub requires: Vec<String>,
    pub commands: Vec<super::CommandSpec>,
    pub contributes: super::Contributes,
    pub optional: Vec<String>,
    /// Absent unless it holds a permission that takes entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entries: Option<super::EntryScope>,
    /// One line, as `plugin.toml` gives it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub has_icon: bool,
    pub has_readme: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginTarget {
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstalledGrant {
    pub grant: super::Grant,
    /// The permissions the plugin holds: every required one and each optional one that is on.
    pub granted: Vec<String>,
    /// Absent for a plugin installed from a directory.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signer: Option<super::SignerInfo>,
}

/// Refused for a built-in, which holds no grant.
pub struct PluginGrant;
impl Contract for PluginGrant {
    const CHANNEL: &'static str = "plugin.grant";
    type Params = PluginTarget;
    type Result = InstalledGrant;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginIcon {
    /// Absent when the package carries none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<crate::image::ImageFetchResult>,
}

/// Read from the installed package or the built-in, never the network.
pub struct PluginIconRead;
impl Contract for PluginIconRead {
    const CHANNEL: &'static str = "plugin.icon";
    type Params = PluginTarget;
    type Result = PluginIcon;
}

/// Markdown the author wrote: a client renders it as untrusted text.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginReadme {
    /// Absent when the plugin has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// Read from the installed package or the built-in, never the network.
pub struct PluginReadmeRead;
impl Contract for PluginReadmeRead {
    const CHANNEL: &'static str = "plugin.readme";
    type Params = PluginTarget;
    type Result = PluginReadme;
}

pub struct PluginList;
impl Contract for PluginList {
    const CHANNEL: &'static str = "plugin.list";
    type Params = Empty;
    type Result = Vec<PluginInfo>;
}

pub struct PluginEnable;
impl Contract for PluginEnable {
    const CHANNEL: &'static str = "plugin.enable";
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginTarget;
    type Result = PluginInfo;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginDisableParams {
    pub id: String,
    /// Without it, an enabled dependent refuses the call with `plugin_required`.
    pub cascade: bool,
}

/// Refused while an enabled plugin requires this one (unless `cascade`) or while
/// the plugin has work running. Its data on disk is untouched.
pub struct PluginDisable;
impl Contract for PluginDisable {
    const CHANNEL: &'static str = "plugin.disable";
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginDisableParams;
    type Result = PluginInfo;
}

/// A built-in cannot be removed, nor a plugin another installed plugin depends on.
pub struct PluginRemove;
impl Contract for PluginRemove {
    const CHANNEL: &'static str = "plugin.remove";
    const CHANGES: Option<Scope> = Some(Scope::Plugins);
    type Params = PluginTarget;
    type Result = Empty;
}

/// Not `Debug`, so the value cannot reach a log line.
#[derive(Serialize, Default, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct PluginSecretParams {
    pub id: String,
    pub key: String,
    pub value: String,
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct SecretFields {
    id: String,
    key: String,
    value: String,
}

// serde's type errors quote the offending value, and the router returns them to the caller and logs them.
impl<'de> Deserialize<'de> for PluginSecretParams {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        SecretFields::deserialize(deserializer)
            .map(|fields| PluginSecretParams {
                id: fields.id,
                key: fields.key,
                value: fields.value,
            })
            .map_err(|_| serde::de::Error::custom("expected an object of string id, key and value"))
    }
}

pub struct PluginSecretSet;
impl Contract for PluginSecretSet {
    const CHANNEL: &'static str = "plugin.secret.set";
    type Params = PluginSecretParams;
    type Result = Empty;
}
