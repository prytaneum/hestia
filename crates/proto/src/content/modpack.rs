//! A pack's index files become ordinary managed content; its `overrides/` land
//! straight in the game directory. Install has its own params per side because
//! a server install carries an EULA and a port.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::content::{ContentFailure, ReleaseChannel};
use crate::error::{EntryKind, EntryTarget};
use crate::game::ProvisionProgress;
use crate::warning::WarningInfo;
use crate::wire::{
    makes_nothing, touches_target, Contract, EntryAccess, Job, JobAccess, JobStarted, Scope,
};

/// Exactly one of `project` (optionally pinned by `version`), `url` or `path`
/// (a daemon-local pack file).
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackRef {
    pub source: String,
    pub project: String,
    pub version: String,
    pub url: String,
    pub path: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum ModpackTarget {
    /// Flavor and versions come from the pack; an empty `name` takes the pack's.
    Create { name: String },
    /// The entry's flavor and game version must already match the pack's.
    Existing { entry: String },
}

impl Default for ModpackTarget {
    fn default() -> Self {
        ModpackTarget::Create {
            name: String::new(),
        }
    }
}

/// A file the pack wrote into the game directory. `sha1` is what was written,
/// so an update can tell whether the user has since edited it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackOverride {
    /// Path relative to the entry's `data/`.
    pub path: String,
    pub sha1: String,
}

/// The pack an entry runs, as the entry's record stores it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstalledModpack {
    /// A platform id (`modrinth`) or the literal `file` for a local import — an
    /// import carries empty project/version ids and cannot be updated.
    pub source: String,
    pub project_id: String,
    pub slug: String,
    pub name: String,
    pub version_id: String,
    pub version_number: String,
    pub game_version: String,
    /// The loader the pack pins, empty for a vanilla pack.
    pub loader: String,
    pub loader_version: String,
    pub icon_url: String,
    pub installed_unix: i64,
    /// The filenames of the managed content the pack installed.
    pub files: Vec<String>,
    pub overrides: Vec<ModpackOverride>,
}

/// `pack` is absent when the entry was not built from one, which is not a
/// `not_found`.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackStatusResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pack: Option<InstalledModpack>,
}

/// `latest_*` is where an unpinned update would move the pack.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackUpdate {
    pub current_version_id: String,
    pub current_version_number: String,
    pub latest_version_id: String,
    pub latest_version_number: String,
    pub updatable: bool,
    /// The pack version built for the game version asked about; may be a pre-release, so it is offered, never applied unpinned.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fitting: Option<ModpackFit>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackFit {
    pub version_id: String,
    pub version_number: String,
    pub channel: ReleaseChannel,
    pub game_version: String,
}

/// Absent when there is nothing to check: no pack, or one no source published,
/// which has no catalogue behind it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackUpdateResult {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update: Option<ModpackUpdate>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstanceModpackInstallParams {
    #[serde(flatten)]
    pub pack: ModpackRef,
    pub target: ModpackTarget,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerModpackInstallParams {
    #[serde(flatten)]
    pub pack: ModpackRef,
    pub target: ModpackTarget,
    /// The caller confirms the user accepted the Minecraft EULA. Required when
    /// the target creates a server; ignored when it names an existing one.
    pub eula: bool,
    /// Pin the new server's game port; `None` picks the lowest free one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub port: Option<u16>,
    pub id: String,
}

/// A pack update carries the entry's game version with it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryModpackUpdateParams {
    pub target: EntryTarget,
    pub to: ModpackMove,
    pub id: String,
}

/// What a game-version change does with the modpack the entry runs: `Move`
/// takes the pack to its build for the new version (when it has one), `Keep`
/// changes the game version alone.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum PackPolicy {
    #[default]
    Move,
    Keep,
}

/// A published `version` (empty for the newest) or a pack file at `path`, never
/// both.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackMove {
    pub version: String,
    pub path: String,
    pub allow_downgrade: bool,
    /// Accept a file that is not the pack the entry runs; without it such a
    /// file is refused as `ModpackDifferentPack`.
    pub allow_other_pack: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryModpackStatusParams {
    pub target: EntryTarget,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryModpackCheckParams {
    pub target: EntryTarget,
    /// Empty asks about the game version the entry runs.
    pub game_version: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryModpackFileParams {
    pub target: EntryTarget,
    pub path: String,
}

/// What updating from a local pack file would do. A file carries no id, so
/// `same_pack` compares the project where a source recognises both and the name
/// otherwise.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackFilePreview {
    pub name: String,
    pub version_number: String,
    pub game_version: String,
    pub same_pack: bool,
    /// The file pins an older game version than the entry runs.
    pub downgrade: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryModpackRemoveParams {
    pub target: EntryTarget,
    /// Drop only the pack itself: its content stays installed as the user's
    /// own, and the game-directory files it wrote are left where they are.
    pub keep_content: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackRemoveResult {
    pub removed_files: u32,
    pub removed_overrides: u32,
    /// Content left installed and handed to the user, when the removal kept it.
    pub released_files: u32,
    /// Override files left in place because the user had edited them.
    pub kept: Vec<String>,
}

pub struct InstanceModpackInstall;
impl Contract for InstanceModpackInstall {
    const CHANNEL: &'static str = "instance.modpack.install";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::INSTANCES_PLUGIN];
    type Params = InstanceModpackInstallParams;
    type Result = JobStarted;
}

impl Job for InstanceModpackInstall {
    type Progress = ProvisionProgress;
    type Done = ModpackDone;
}

pub struct ServerModpackInstall;
impl Contract for ServerModpackInstall {
    const CHANNEL: &'static str = "server.modpack.install";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::SERVERS_PLUGIN];
    type Params = ServerModpackInstallParams;
    type Result = JobStarted;
}

impl Job for ServerModpackInstall {
    type Progress = ProvisionProgress;
    type Done = ModpackDone;
}

pub struct ServerModpackUpdate;
impl Contract for ServerModpackUpdate {
    const CHANNEL: &'static str = "server.modpack.update";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::SERVERS_PLUGIN];
    type Params = EntryModpackUpdateParams;
    type Result = JobStarted;
}

impl Job for ServerModpackUpdate {
    type Progress = ProvisionProgress;
    type Done = ModpackDone;
}

pub struct InstanceModpackUpdate;
impl Contract for InstanceModpackUpdate {
    const CHANNEL: &'static str = "instance.modpack.update";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::INSTANCES_PLUGIN];
    type Params = EntryModpackUpdateParams;
    type Result = JobStarted;
}

impl Job for InstanceModpackUpdate {
    type Progress = ProvisionProgress;
    type Done = ModpackDone;
}

pub struct ServerModpackStatus;
impl Contract for ServerModpackStatus {
    const CHANNEL: &'static str = "server.modpack.status";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::SERVERS_PLUGIN];
    type Params = EntryModpackStatusParams;
    type Result = ModpackStatusResult;
}

pub struct InstanceModpackStatus;
impl Contract for InstanceModpackStatus {
    const CHANNEL: &'static str = "instance.modpack.status";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::INSTANCES_PLUGIN];
    type Params = EntryModpackStatusParams;
    type Result = ModpackStatusResult;
}

pub struct ServerModpackPreviewUpdate;
impl Contract for ServerModpackPreviewUpdate {
    const CHANNEL: &'static str = "server.modpack.preview_update";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::SERVERS_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryModpackFileParams;
    type Result = ModpackFilePreview;
}

pub struct InstanceModpackPreviewUpdate;
impl Contract for InstanceModpackPreviewUpdate {
    const CHANNEL: &'static str = "instance.modpack.preview_update";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::INSTANCES_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryModpackFileParams;
    type Result = ModpackFilePreview;
}

pub struct ServerModpackCheckUpdate;
impl Contract for ServerModpackCheckUpdate {
    const CHANNEL: &'static str = "server.modpack.check_update";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::SERVERS_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryModpackCheckParams;
    type Result = ModpackUpdateResult;
}

pub struct InstanceModpackCheckUpdate;
impl Contract for InstanceModpackCheckUpdate {
    const CHANNEL: &'static str = "instance.modpack.check_update";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::INSTANCES_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryModpackCheckParams;
    type Result = ModpackUpdateResult;
}

pub struct ServerModpackRemove;
impl Contract for ServerModpackRemove {
    const CHANNEL: &'static str = "server.modpack.remove";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryModpackRemoveParams;
    type Result = ModpackRemoveResult;
}

pub struct InstanceModpackRemove;
impl Contract for InstanceModpackRemove {
    const CHANNEL: &'static str = "instance.modpack.remove";
    const OWNERS: &'static [&'static str] =
        &[crate::wire::CONTENT_PLUGIN, crate::wire::INSTANCES_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryModpackRemoveParams;
    type Result = ModpackRemoveResult;
}

/// `entry` is the id it landed in. A cancel discards an entry the job was
/// creating; an existing one keeps what was written until the next install or
/// update.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ModpackDone {
    pub entry: String,
    pub entry_name: String,
    pub pack: InstalledModpack,
    /// The install continues past them.
    #[serde(default)]
    pub failures: Vec<ContentFailure>,
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

touches_target!(ServerModpackUpdate, InstanceModpackUpdate);
makes_nothing!(ServerModpackUpdate, InstanceModpackUpdate);

macro_rules! modpack_install {
    ($contract:ty, $kind:expr) => {
        impl EntryAccess for $contract {
            fn touches(params: &<$contract as Contract>::Params) -> Vec<EntryTarget> {
                match &params.target {
                    ModpackTarget::Existing { entry } => {
                        vec![EntryTarget::new($kind, entry.clone())]
                    }
                    ModpackTarget::Create { .. } => Vec::new(),
                }
            }

            fn creates(_: &<$contract as Contract>::Result) -> Vec<EntryTarget> {
                Vec::new()
            }
        }

        impl JobAccess for $contract {
            fn creates_done(done: &<$contract as Job>::Done) -> Vec<EntryTarget> {
                vec![EntryTarget::new($kind, done.entry.clone())]
            }
        }
    };
}

modpack_install!(ServerModpackInstall, EntryKind::Server);
modpack_install!(InstanceModpackInstall, EntryKind::Instance);
