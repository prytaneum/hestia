//! Unlike a server, an instance is only a record at create time: the launch job
//! materialises its files.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::content::{ContentFailure, ContentKind, PackPolicy};
use crate::entry::{
    DiskBreakdown, EntryIcon, InstanceConfigGet, InstanceConfigSet, InstanceRemove, InstanceRename,
    InstanceStop, ProcessInfo,
};
use crate::error::{EntryKind, EntryTarget};
use crate::game::{ConfigEntry, ProvisionProgress};
use crate::warning::WarningInfo;
use crate::wire::{acts_on, makes_nothing, Contract, Empty, EntryAccess, Job, JobStarted, Scope};

/// The stored record plus its live sessions; an instance can run more than once
/// at a time.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceInfo {
    pub id: String,
    pub name: String,
    pub flavor: String,
    pub game_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    pub java_major: i32,
    pub created_unix: i64,
    /// `None` until first played.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played_unix: Option<i64>,
    /// Across every session the daemon has observed.
    pub playtime_seconds: i64,
    /// The content kinds this instance can take.
    #[serde(default)]
    pub accepts: Vec<ContentKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<EntryIcon>,
    pub sessions: Vec<ProcessInfo>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceCreateParams {
    /// Display name; defaults to `<flavor>-<version>` when empty.
    pub name: String,
    pub flavor: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    /// Create-time settings applied after the record is registered (memory,
    /// jvm-args).
    pub config: Vec<ConfigEntry>,
}

pub struct InstanceCreate;
impl Contract for InstanceCreate {
    const CHANNEL: &'static str = "instance.create";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    const TIMEOUT: Duration = Duration::from_secs(60);
    type Params = InstanceCreateParams;
    type Result = InstanceInfo;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceUpdateParams {
    /// Instance name or id.
    pub instance: String,
    /// The game version to move to (either direction; a downgrade needs
    /// `allow_downgrade`).
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    /// The caller confirms the user accepted the risk of moving to an older
    /// version (saves do not downgrade).
    pub allow_downgrade: bool,
    /// Whether a modpack the instance runs moves with the game version.
    pub pack: PackPolicy,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceUpdateDone {
    pub instance: InstanceInfo,
    pub warnings: Vec<WarningInfo>,
    /// Content a pack moved along with the update could not install; the
    /// update continues past them.
    pub failures: Vec<ContentFailure>,
}

/// A job, because moving a pack downloads its content. A cancel leaves the
/// instance on the version it had, or on the pack's new one if the cancel came
/// after the version moved.
pub struct InstanceUpdate;
impl Contract for InstanceUpdate {
    const CHANNEL: &'static str = "instance.update";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceUpdateParams;
    type Result = JobStarted;
}

impl Job for InstanceUpdate {
    type Progress = ProvisionProgress;
    type Done = InstanceUpdateDone;
}

pub struct InstanceList;
impl Contract for InstanceList {
    const CHANNEL: &'static str = "instance.list";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = Empty;
    type Result = Vec<InstanceInfo>;
}

/// An instance by id or name.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceRef {
    pub instance: String,
}

/// Everything that does not depend on the live sessions. The disk figure is a
/// directory walk, so this is never listed.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceDetails {
    pub id: String,
    pub name: String,
    pub flavor: String,
    pub game_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loader_version: Option<String>,
    pub java_major: i32,
    pub created_unix: i64,
    /// `None` until first played.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played_unix: Option<i64>,
    /// Across every observed session.
    pub playtime_seconds: i64,
    /// The entry root (`instances/<id>/`) — hestia's namespace.
    pub entry_dir: String,
    /// The game's working directory (`instances/<id>/data/`).
    pub data_dir: String,
    pub disk_bytes: u64,
    pub disk_breakdown: DiskBreakdown,
}

pub struct InstanceInfoQuery;
impl Contract for InstanceInfoQuery {
    const CHANNEL: &'static str = "instance.info";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceRef;
    type Result = InstanceDetails;
}

/// `level.dat` `GameType`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    #[default]
    Survival,
    Creative,
    Adventure,
    Spectator,
}

impl fmt::Display for GameMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            GameMode::Survival => "survival",
            GameMode::Creative => "creative",
            GameMode::Adventure => "adventure",
            GameMode::Spectator => "spectator",
        })
    }
}

/// `level.dat` `Difficulty`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, Default, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Peaceful,
    Easy,
    #[default]
    Normal,
    Hard,
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Difficulty::Peaceful => "peaceful",
            Difficulty::Easy => "easy",
            Difficulty::Normal => "normal",
            Difficulty::Hard => "hard",
        })
    }
}

/// One save world, described from its `level.dat`. Every field but `folder` is
/// best-effort: a world that cannot be read still lists, with `read` false.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct WorldInfo {
    /// The directory under `data/saves/`: the identity every other call takes.
    pub folder: String,
    /// `LevelName`, which need not match the folder.
    pub name: String,
    /// Whether `level.dat` could be read.
    pub read: bool,
    /// `Version.Name`, e.g. `1.21.1`; empty for a save too old to carry it.
    pub version: String,
    pub game_mode: GameMode,
    pub difficulty: Difficulty,
    pub hardcore: bool,
    /// `allowCommands` — cheats.
    pub cheats: bool,
    /// `LastPlayed` in seconds; the save stores milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played_unix: Option<i64>,
    pub size_bytes: u64,
    /// The save's `icon.png` as base64, or empty. Inlined because serving a path
    /// would open the webview's asset protocol to the whole data home, which
    /// also holds `accounts.json`.
    pub icon: String,
}

/// The instance's save worlds, sorted by folder name.
pub struct InstanceWorlds;
impl Contract for InstanceWorlds {
    const CHANNEL: &'static str = "instance.worlds";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceRef;
    type Result = Vec<WorldInfo>;
}

/// Something a session joined, from the game's Quick Play log. Launching
/// `instance` with `target` returns to it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct RecentPlay {
    /// The instance's id.
    pub instance: String,
    pub instance_name: String,
    pub target: QuickPlay,
    /// The display name of the world, server or Realm.
    pub name: String,
    pub game_mode: GameMode,
    pub played_unix: i64,
    /// Base64 PNG or empty, inlined as [`WorldInfo::icon`] is.
    #[serde(default)]
    pub icon: String,
}

/// Across every instance, most recent first, capped.
pub struct InstanceRecent;
impl Contract for InstanceRecent {
    const CHANNEL: &'static str = "instance.recent";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = Empty;
    type Result = Vec<RecentPlay>;
}

/// One entry of the multiplayer list. `servers.dat` is the game's file and is
/// rewritten whole, so an entry keeps every field it came with.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerEntry {
    pub name: String,
    /// `host` or `host:port` exactly as the game stores it.
    pub address: String,
    /// Base64 PNG or empty, inlined as [`WorldInfo::icon`] is.
    pub icon: String,
    /// Whether the game auto-accepts the server's resource pack.
    pub accept_textures: bool,
    /// The game's own scratch rows (direct connect), which the list does not show.
    pub hidden: bool,
}

/// In the file's order, which is the order the game shows.
pub struct InstanceServers;
impl Contract for InstanceServers {
    const CHANNEL: &'static str = "instance.servers";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceRef;
    type Result = Vec<ServerEntry>;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceServerEditParams {
    pub instance: String,
    /// The entry to rewrite, by name or address; empty appends a new one.
    pub server: String,
    pub name: String,
    pub address: String,
    pub accept_textures: bool,
}

/// An edit made under a running session is reported as a warning, not refused.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceServersWriteResult {
    pub servers: Vec<ServerEntry>,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

pub struct InstanceServerEdit;
impl Contract for InstanceServerEdit {
    const CHANNEL: &'static str = "instance.server.edit";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = InstanceServerEditParams;
    type Result = InstanceServersWriteResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceServerRef {
    pub instance: String,
    /// The entry to act on, by name or address.
    pub server: String,
}

pub struct InstanceServerRemove;
impl Contract for InstanceServerRemove {
    const CHANNEL: &'static str = "instance.server.remove";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = InstanceServerRef;
    type Result = InstanceServersWriteResult;
}

/// The whole order travels at once, as the file is rewritten whole.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceServersArrangeParams {
    pub instance: String,
    /// Every visible entry, by name or address, in its new order; anything else
    /// is refused. Hidden entries are not named and keep their slots.
    pub order: Vec<String>,
}

pub struct InstanceServersArrange;
impl Contract for InstanceServersArrange {
    const CHANNEL: &'static str = "instance.servers.arrange";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = InstanceServersArrangeParams;
    type Result = InstanceServersWriteResult;
}

/// For any address; `server.ping` takes a managed server instead.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct AddressPingParams {
    /// `host` or `host:port`; the port defaults to 25565.
    pub address: String,
}

pub struct AddressPing;
impl Contract for AddressPing {
    const CHANNEL: &'static str = "minecraft.ping";
    type Params = AddressPingParams;
    type Result = crate::server::ServerPingResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceLaunchParams {
    pub instance: String,
    /// Account name or uuid; empty picks the sole signed-in account.
    pub account: String,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
    /// Without it a running instance is refused.
    #[serde(default)]
    pub new_session: bool,
    /// Refused before 1.20.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quick_play: Option<QuickPlay>,
    /// Launch without contacting Microsoft, with an unusable token: singleplayer
    /// only.
    #[serde(default)]
    pub offline: bool,
    /// Stop sessions first, after the account check, so an expired sign-in fails
    /// before the game is stopped. Replacing the only session needs no
    /// `new_session`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace: Option<Replace>,
}

/// Which running sessions a launch stops before it starts.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", tag = "kind", content = "session")]
pub enum Replace {
    All,
    /// One session's process id.
    One(String),
}

/// What a launch joins directly.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case", tag = "kind", content = "target")]
pub enum QuickPlay {
    /// The folder under `data/saves/`, not the display name.
    World(String),
    /// `host` or `host:port`.
    Server(String),
    /// A Realm's numeric id.
    Realm(String),
}

/// A job. A cancel stops it before the game is spawned; downloaded files stay.
pub struct InstanceLaunch;
impl Contract for InstanceLaunch {
    const CHANNEL: &'static str = "instance.launch";
    const OWNERS: &'static [&'static str] = &[crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceLaunchParams;
    type Result = JobStarted;
}

impl Job for InstanceLaunch {
    type Progress = ProvisionProgress;
    type Done = InstanceLaunchDone;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct InstanceLaunchDone {
    pub process_id: String,
    pub pid: u32,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

fn instance(entry: &str) -> Vec<EntryTarget> {
    vec![EntryTarget::new(EntryKind::Instance, entry)]
}

acts_on!(
    InstanceList => |_| Vec::new(),
    InstanceInfoQuery => |p| instance(&p.instance),
    InstanceWorlds => |p| instance(&p.instance),
    InstanceServers => |p| instance(&p.instance),
    InstanceUpdate => |p| instance(&p.instance),
    InstanceLaunch => |p| instance(&p.instance),
    InstanceRemove => |p| vec![p.clone()],
    InstanceRename => |p| vec![p.target.clone()],
    InstanceStop => |p| vec![p.target.clone()],
    InstanceConfigGet => |p| vec![p.target.clone()],
    InstanceConfigSet => |p| vec![p.target.clone()],
);

impl EntryAccess for InstanceCreate {
    fn touches(_: &InstanceCreateParams) -> Vec<EntryTarget> {
        Vec::new()
    }

    fn creates(created: &InstanceInfo) -> Vec<EntryTarget> {
        instance(&created.id)
    }
}

makes_nothing!(InstanceUpdate, InstanceLaunch);
