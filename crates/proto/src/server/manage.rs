//! A server is fully provisioned at create time, so `start` is an immediate
//! spawn.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::content::{ContentFailure, ContentKind, PackPolicy};
use crate::entry::{DiskBreakdown, EntryIcon, ProcessInfo};
use crate::game::{ConfigEntry, Edition, ProvisionProgress};
use crate::instance::WorldInfo;
use crate::warning::WarningInfo;
use crate::wire::{Contract, Empty, Job, JobStarted, Topic};

#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PortProtocol {
    #[default]
    Tcp,
    Udp,
}

/// A port a server binds and the protocol a firewall must open for it.
#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerPort {
    pub port: u16,
    pub protocol: PortProtocol,
}

/// The stored record plus, once started, the process snapshot.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerInfo {
    pub id: String,
    pub name: String,
    pub flavor: String,
    pub game_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    pub edition: Edition,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java_major: Option<i32>,
    pub created_unix: i64,
    /// False while the create job is still provisioning files.
    pub ready: bool,
    /// Allocated at create and stable thereafter — players connect to it.
    pub game_port: u16,
    /// Every port the server binds, the game port first.
    pub ports: Vec<ServerPort>,
    /// True once RCON is configured, which happens at the first start.
    pub console: bool,
    /// The content kinds this server can take, from its flavor and side.
    #[serde(default)]
    pub accepts: Vec<ContentKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<EntryIcon>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub process: Option<ProcessInfo>,
}

/// Everything that does not depend on the live process. The disk figure is a
/// directory walk, so this is never listed.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerDetails {
    pub id: String,
    pub name: String,
    pub flavor: String,
    pub game_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub java_major: Option<i32>,
    pub created_unix: i64,
    pub game_port: u16,
    /// The entry root (`servers/<id>/`) — hestia's namespace.
    pub entry_dir: String,
    /// The game's working directory (`servers/<id>/data/`).
    pub data_dir: String,
    pub disk_bytes: u64,
    pub disk_breakdown: DiskBreakdown,
    /// The JVM flags the server actually starts with, which may come from the
    /// flavor even when the `jvm-args` setting is unset.
    #[serde(default)]
    pub jvm_args: Vec<String>,
    pub jvm_args_source: JvmArgsSource,
    /// The warnings that are still true.
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

/// Which layer the effective `jvm-args` came from, innermost first.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum JvmArgsSource {
    /// Nothing set them anywhere; the server runs on the JVM's own defaults.
    #[default]
    None,
    /// The entry's own `jvm-args`.
    Entry,
    /// The launcher-wide `defaults.jvm-args`.
    Defaults,
    /// The flavor's published recommendation.
    Flavor,
}

pub struct ServerDetail;
impl Contract for ServerDetail {
    const CHANNEL: &'static str = "server.info";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerRef;
    type Result = ServerDetails;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerCreateParams {
    /// Display name; defaults to `<flavor>-<version>` when empty.
    pub name: String,
    pub edition: Edition,
    pub flavor: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    /// The caller confirms the user accepted the Minecraft EULA.
    pub eula: bool,
    /// Pin the game port; `None` picks the lowest free one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    /// Create-time settings applied after the record is registered (memory,
    /// jvm-args, and any `server.properties` key).
    pub config: Vec<ConfigEntry>,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

/// A job. A cancel discards the half-provisioned record, exactly as a failed
/// create does — nothing un-startable is left behind.
pub struct ServerCreate;
impl Contract for ServerCreate {
    const CHANNEL: &'static str = "server.create";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerCreateParams;
    type Result = JobStarted;
}

impl Job for ServerCreate {
    type Progress = ProvisionProgress;
    type Done = ServerDone;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerUpdateParams {
    /// Server name or id.
    pub server: String,
    /// The game version to move to (either direction; a downgrade needs
    /// `allow_downgrade`).
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    /// The caller confirms the user accepted the risk of moving to an older
    /// version (world data does not downgrade).
    pub allow_downgrade: bool,
    /// Stop a running server for the update and start it again afterwards,
    /// whether the update succeeded or not. Without it a running server is
    /// refused.
    pub restart: bool,
    /// Whether a modpack the server runs moves with the game version.
    pub pack: PackPolicy,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

/// A job. A cancel leaves the server on the phase the update reached, to be
/// recovered by updating again; its pre-update backup is already on disk.
pub struct ServerUpdate;
impl Contract for ServerUpdate {
    const CHANNEL: &'static str = "server.update";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerUpdateParams;
    type Result = JobStarted;
}

impl Job for ServerUpdate {
    type Progress = ProvisionProgress;
    type Done = ServerDone;
}

pub struct ServerList;
impl Contract for ServerList {
    const CHANNEL: &'static str = "server.list";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = Empty;
    type Result = Vec<ServerInfo>;
}

/// A server by id or name.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerRef {
    pub server: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerStartResult {
    pub process_id: String,
    pub pid: u32,
    pub warnings: Vec<WarningInfo>,
}

pub struct ServerStart;
impl Contract for ServerStart {
    const CHANNEL: &'static str = "server.start";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(60);
    type Params = ServerRef;
    type Result = ServerStartResult;
}

pub struct ServerRestart;
impl Contract for ServerRestart {
    const CHANNEL: &'static str = "server.restart";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    /// Answers once the new process is up, so it outlasts the wait for the old
    /// one to exit.
    const TIMEOUT: Duration = Duration::from_secs(150);
    type Params = ServerRef;
    type Result = ServerStartResult;
}

pub struct ServerStatus;
impl Contract for ServerStatus {
    const CHANNEL: &'static str = "server.status";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerRef;
    type Result = ServerInfo;
}

/// Server List Ping snapshot over the game port; only a running server answers.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerPingResult {
    pub players_online: u32,
    pub players_max: u32,
    pub motd: String,
    pub version: String,
    /// Base64 PNG without the `data:` prefix, like
    /// [`crate::instance::ServerEntry::icon`]. Empty when the server sends none,
    /// or one this build will not inline.
    pub favicon: String,
}

/// A Java server's one world, or every world a Bedrock server holds with the
/// active one first and then the most recently played. `folder` is the name
/// `level-name` takes.
pub struct ServerWorlds;
impl Contract for ServerWorlds {
    const CHANNEL: &'static str = "server.worlds";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerRef;
    type Result = Vec<WorldInfo>;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerWorldImportParams {
    /// Server name or id.
    pub server: String,
    /// A `.mcworld` on the daemon's machine; absolute.
    pub path: String,
    /// Make the imported world the server's `level-name`.
    #[serde(rename = "use")]
    pub activate: bool,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

/// A job, Bedrock servers only, refused while the server runs. A cancel or a
/// failure leaves no partial world folder.
pub struct ServerWorldImport;
impl Contract for ServerWorldImport {
    const CHANNEL: &'static str = "server.worlds.import";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerWorldImportParams;
    type Result = JobStarted;
}

impl Job for ServerWorldImport {
    type Progress = ProvisionProgress;
    type Done = WorldInfo;
}

pub struct ServerPing;
impl Contract for ServerPing {
    const CHANNEL: &'static str = "server.ping";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerRef;
    type Result = ServerPingResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerCommandParams {
    pub server: String,
    pub command: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerCommandResult {
    pub response: String,
}

pub struct ServerCommand;
impl Contract for ServerCommand {
    const CHANNEL: &'static str = "server.command";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerCommandParams;
    type Result = ServerCommandResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerCommandCompleteParams {
    pub server: String,
    pub line: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerCommandCompleteResult {
    /// What the line's last word can become.
    pub completions: Vec<String>,
    /// The arguments accepted in its place, as the server names them (`<targets>`).
    pub arguments: Vec<String>,
}

pub struct ServerCommandComplete;
impl Contract for ServerCommandComplete {
    const CHANNEL: &'static str = "server.command.complete";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerCommandCompleteParams;
    type Result = ServerCommandCompleteResult;
}

/// One `server.properties` key. The key set moves with the game version, so a
/// front-end knows no key by name.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerProperty {
    pub key: String,
    pub value: String,
    /// What the server itself writes for this key; absent for a key its
    /// version does not define, or before a schema has been derived.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// Owned by hestia; a write to it is refused.
    pub managed: bool,
    /// A credential, sent blank.
    pub secret: bool,
    /// Pinned by another setting right now (hardcore fixes the difficulty and
    /// the gamemode); a write to it is refused until that one changes.
    pub locked: bool,
}

/// Ordered by key.
pub struct ServerProperties;
impl Contract for ServerProperties {
    const CHANNEL: &'static str = "server.properties";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerRef;
    type Result = Vec<ServerProperty>;
}

/// A finished create or update.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ServerDone {
    pub server: ServerInfo,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
    /// Content a pack moved along with an update could not install; the update
    /// continues past them.
    #[serde(default)]
    pub failures: Vec<ContentFailure>,
}

/// A started server answered a Server List Ping, so it accepts players. Sent once
/// per start, and again for a server the daemon re-adopts after a restart.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerReadyEvent {
    pub id: String,
}
impl Topic for ServerReadyEvent {
    const TOPIC: &'static str = "server.ready";
}
