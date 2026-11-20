//! The verbs a server and an instance share. The catalogue calls take the side in
//! the payload; the rest are one channel per kind (`server.stop`,
//! `instance.stop`) over the same payload, so each kind's plugin gates its own.

use serde::{Deserialize, Serialize};

use crate::change::Scope;
use crate::contract::{Contract, Empty};
use crate::error::{EntryKind, EntryTarget};
use crate::keys::KeyRule;
use crate::minecraft::{ConfigEntry, Edition, FlavorsResult, GameVersion};
use crate::process::ProcessLogLine;

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryFlavorsParams {
    pub kind: EntryKind,
}

pub struct EntryFlavors;
impl Contract for EntryFlavors {
    const CHANNEL: &'static str = "entry.flavors";
    type Params = EntryFlavorsParams;
    type Result = FlavorsResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryVersionsParams {
    pub kind: EntryKind,
    pub edition: Edition,
    pub flavor: String,
}

pub struct EntryVersions;
impl Contract for EntryVersions {
    const CHANNEL: &'static str = "entry.versions";
    type Params = EntryVersionsParams;
    type Result = Vec<GameVersion>;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryLoadersParams {
    pub kind: EntryKind,
    pub edition: Edition,
    pub flavor: String,
    pub version: String,
}

/// Loader builds newest-first; empty for a flavor with no pickable loader
/// version (vanilla, and loaders that pin one build per game version).
pub struct EntryLoaders;
impl Contract for EntryLoaders {
    const CHANNEL: &'static str = "entry.loaders";
    type Params = EntryLoadersParams;
    type Result = Vec<String>;
}

/// Refused while the entry runs.
pub struct ServerRemove;
impl Contract for ServerRemove {
    const CHANNEL: &'static str = "server.remove";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryTarget;
    type Result = Empty;
}

/// Refused while the entry runs.
pub struct InstanceRemove;
impl Contract for InstanceRemove {
    const CHANNEL: &'static str = "instance.remove";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryTarget;
    type Result = Empty;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryRenameParams {
    pub target: EntryTarget,
    /// The new display name; the id (directory slug) is re-derived from it.
    pub name: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryRenamed {
    pub id: String,
    pub name: String,
}

pub struct ServerRename;
impl Contract for ServerRename {
    const CHANNEL: &'static str = "server.rename";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryRenameParams;
    type Result = EntryRenamed;
}

pub struct InstanceRename;
impl Contract for InstanceRename {
    const CHANNEL: &'static str = "instance.rename";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryRenameParams;
    type Result = EntryRenamed;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryStopParams {
    pub target: EntryTarget,
    /// One of an instance's sessions; all of them otherwise. A server has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
}

pub struct ServerStop;
impl Contract for ServerStop {
    const CHANNEL: &'static str = "server.stop";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    type Params = EntryStopParams;
    type Result = Empty;
}

pub struct InstanceStop;
impl Contract for InstanceStop {
    const CHANNEL: &'static str = "instance.stop";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    type Params = EntryStopParams;
    type Result = Empty;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryLogsParams {
    pub target: EntryTarget,
    /// One of an instance's sessions; the newest running (else newest) otherwise.
    /// A server has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Return only the last `tail` lines when set; all buffered lines otherwise.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tail: Option<usize>,
}

pub struct ServerLogs;
impl Contract for ServerLogs {
    const CHANNEL: &'static str = "server.logs";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    type Params = EntryLogsParams;
    type Result = Vec<ProcessLogLine>;
}

pub struct InstanceLogs;
impl Contract for InstanceLogs {
    const CHANNEL: &'static str = "instance.logs";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    type Params = EntryLogsParams;
    type Result = Vec<ProcessLogLine>;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryConfigGetParams {
    pub target: EntryTarget,
    pub key: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryConfigValue {
    pub value: String,
}

pub struct ServerConfigGet;
impl Contract for ServerConfigGet {
    const CHANNEL: &'static str = "server.config.get";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    type Params = EntryConfigGetParams;
    type Result = EntryConfigValue;
}

pub struct InstanceConfigGet;
impl Contract for InstanceConfigGet {
    const CHANNEL: &'static str = "instance.config.get";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    type Params = EntryConfigGetParams;
    type Result = EntryConfigValue;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryConfigSetParams {
    pub target: EntryTarget,
    pub key: String,
    pub value: String,
}

pub struct ServerConfigSet;
impl Contract for ServerConfigSet {
    const CHANNEL: &'static str = "server.config.set";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryConfigSetParams;
    type Result = Empty;
}

pub struct InstanceConfigSet;
impl Contract for InstanceConfigSet {
    const CHANNEL: &'static str = "instance.config.set";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryConfigSetParams;
    type Result = Empty;
}

/// The entry's settings, and the rules a form validates them with.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryConfigListResult {
    pub entries: Vec<ConfigEntry>,
    pub rules: Vec<KeyRule>,
}

pub struct ServerConfigList;
impl Contract for ServerConfigList {
    const CHANNEL: &'static str = "server.config.list";
    const OWNERS: &'static [&'static str] = &[crate::naming::SERVERS_PLUGIN];
    type Params = EntryTarget;
    type Result = EntryConfigListResult;
}

pub struct InstanceConfigList;
impl Contract for InstanceConfigList {
    const CHANNEL: &'static str = "instance.config.list";
    const OWNERS: &'static [&'static str] = &[crate::naming::INSTANCES_PLUGIN];
    type Params = EntryTarget;
    type Result = EntryConfigListResult;
}
