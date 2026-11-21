//! Third-party content vocabulary shared by both sides of the socket. A *source*
//! is a platform (modrinth, curseforge, …); a source lists *projects* (mods,
//! modpacks, resourcepacks, shaders), each with its downloadable *versions*, and
//! resolves a modpack version into the file manifest a launcher installs. The
//! types are normalized so a front-end never sees a platform's raw shape, and all
//! carry `#[serde(default)]` so an older/newer peer decodes additive fields.

use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::access::{makes_nothing, touches_nothing, touches_target};
use crate::change::Scope;
use crate::contract::{Contract, Empty, Topic};
use crate::error::{EntryTarget, ErrorInfo};
use crate::job::{Job, JobStarted};
use crate::minecraft::{Artifact, Edition, ProvisionProgress};
use crate::warning::WarningInfo;

/// What a project is — the second selector level after the source.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ContentKind {
    #[default]
    Mod,
    Modpack,
    ResourcePack,
    Shader,
    DataPack,
    Plugin,
    BehaviorPack,
}

impl fmt::Display for ContentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ContentKind::Mod => "mod",
            ContentKind::Modpack => "modpack",
            ContentKind::ResourcePack => "resource pack",
            ContentKind::Shader => "shader",
            ContentKind::DataPack => "datapack",
            ContentKind::Plugin => "plugin",
            ContentKind::BehaviorPack => "behaviour pack",
        })
    }
}

/// Whether a project (or a modpack file) is meant for the client, the server,
/// both, or neither. `Unknown` when the source does not say.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum SideSupport {
    Required,
    Optional,
    Unsupported,
    #[default]
    Unknown,
}

/// A version's release stability.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ReleaseChannel {
    #[default]
    Release,
    Beta,
    Alpha,
}

/// A source platform a plugin provides — the first selector level. A
/// source that is registered but cannot serve yet is listed too, with the
/// setting it waits on in `requires_setting`; a front-end offers the others, and
/// `kinds` is what this one catalogues, so it is offered for those kinds alone.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentSource {
    pub id: String,
    pub name: String,
    pub kinds: Vec<ContentKind>,
    /// The game editions its catalogue is for; a front-end offers it to entries of those alone.
    pub editions: Vec<Edition>,
    /// The setting the user has not set yet, which is why the source does not
    /// serve; absent once it can.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_setting: Option<RequiredSetting>,
}

/// A setting a source cannot serve without: `key` of the plugin `plugin`.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct RequiredSetting {
    pub plugin: String,
    pub key: String,
}

/// The project and version a source recognised in the URL of a file it
/// serves: the answer of the `content-source` export's `recognise-file-url`.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct SourceFileRef {
    pub project: String,
    pub version: String,
}

/// A gallery image on a project. Search hits carry only `url`; the detail call
/// fills the caption fields.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct GalleryImage {
    pub url: String,
    pub featured: bool,
    pub title: String,
    pub description: String,
}

/// A project, as a search hit or a detail. `body` (the long description) is only
/// filled by the detail call; `icon_url`/`gallery` carry images for the desktop UI.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentProject {
    pub source: String,
    pub id: String,
    pub slug: String,
    /// What to install this as — the requested kind whenever `kinds` has it,
    /// since Modrinth types a datapack project as a mod.
    pub kind: ContentKind,
    /// Every kind the project publishes, derived from its loaders.
    pub kinds: Vec<ContentKind>,
    pub title: String,
    pub description: String,
    pub body: String,
    pub author: String,
    pub categories: Vec<String>,
    pub downloads: u64,
    pub follows: u64,
    pub icon_url: String,
    pub gallery: Vec<GalleryImage>,
    pub client_side: SideSupport,
    pub server_side: SideSupport,
}

/// One downloadable file of a version; `primary` marks the main artifact.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentFile {
    pub artifact: Artifact,
    pub primary: bool,
}

/// How a dependency relates to the version that declares it.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum DependencyKind {
    #[default]
    Required,
    Optional,
    Incompatible,
    Embedded,
}

/// A dependency on another project (and optionally a specific version of it).
/// Either id may be empty when the source pins only the other.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentDependency {
    pub project_id: String,
    pub version_id: String,
    pub kind: DependencyKind,
}

/// A downloadable version of a project.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentVersion {
    pub source: String,
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub version_number: String,
    pub channel: ReleaseChannel,
    pub game_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub featured: bool,
    pub date_published: String,
    pub downloads: u64,
    pub files: Vec<ContentFile>,
    pub dependencies: Vec<ContentDependency>,
}

/// How search results are ordered.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum SearchSort {
    #[default]
    Relevance,
    Downloads,
    Follows,
    Newest,
    Updated,
}

/// A paginated search over a source. `source` empty selects the default source;
/// `limit` is clamped to `1..=100` by the provider.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct SearchQuery {
    pub source: String,
    pub kind: ContentKind,
    pub query: String,
    /// Loader names a hit may be built for, any of them; empty filters none.
    pub loaders: Vec<String>,
    pub game_version: Option<String>,
    pub categories: Vec<String>,
    pub sort: SearchSort,
    pub limit: u32,
    pub offset: u32,
}

/// A page of search hits. `total` is the full match count for paging.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct SearchResult {
    pub hits: Vec<ContentProject>,
    pub offset: u32,
    pub limit: u32,
    pub total: u32,
}

/// The versions of a project, optionally filtered by game version and by loader:
/// a version built for any of `loaders` matches, and empty filters none.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct VersionQuery {
    pub source: String,
    pub project: String,
    pub loaders: Vec<String>,
    pub game_version: Option<String>,
}

/// One file a modpack pulls in, at its path relative to the game directory.
/// The identity fields are empty where the pack does not say which release it is.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ModpackFile {
    pub path: String,
    pub artifact: Artifact,
    pub client: SideSupport,
    pub server: SideSupport,
    pub source: String,
    pub project_id: String,
    pub version_id: String,
    pub version_number: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<ContentProject>,
}

/// A resolved modpack: the loader/game version it targets and the files it
/// pulls from the network. A pack's own `overrides/` are carried inside the
/// archive rather than listed here, so they stay an install-time concern (see
/// [`crate::modpack`]) and never cross the wire.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ResolvedModpack {
    pub source: String,
    pub project_id: String,
    pub version_id: String,
    pub version_number: String,
    pub name: String,
    pub summary: String,
    pub game_version: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub files: Vec<ModpackFile>,
}

/// `kind` is the browse context, stamped onto the answer when supported.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ProjectParams {
    pub source: String,
    pub project: String,
    pub kind: Option<ContentKind>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ResolveUrlParams {
    pub url: String,
}

/// A source page URL resolved to what it names: the project, and the version it
/// pins when the URL is a version page (empty for a project page).
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ResolvedUrl {
    pub project: ContentProject,
    pub version_id: String,
}

/// One installed content item, as the entry's index records it. `source` is a
/// platform id (`modrinth`) or the literal `file` for a local import — imports
/// carry empty project/version ids and cannot be updated.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct InstalledContent {
    pub kind: ContentKind,
    pub source: String,
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub version_id: String,
    pub version_number: String,
    pub filename: String,
    pub sha1: String,
    pub url: String,
    /// The project's icon, carried for the desktop UI. A local-file import has
    /// no project, so it carries a `data:` URI of the icon its archive embeds,
    /// or nothing.
    pub icon_url: String,
    pub installed_unix: i64,
    /// For datapacks: the save worlds (relative to the entry's `data/`) the
    /// managed file is mirrored into, empty meaning every world the entry has.
    /// Always empty for the other kinds, which mirror into one flat dir.
    pub worlds: Vec<String>,
    /// Who put the item in the pool: empty = user-installed; a modpack tags
    /// its installs `modpack:<project>`.
    pub origin: String,
    /// Whether the launch-time mirror places this item in the game's load dirs.
    /// A disabled item keeps its managed copy and provenance, and is not loaded.
    pub enabled: bool,
    /// For datapacks: worlds it targets but is not loaded in — the per-world
    /// twin of `enabled`. Empty for the other kinds.
    pub disabled_worlds: Vec<String>,
    /// Kept at its version: "update all" and auto-update pass it by. Choosing
    /// a version sets it; updating the item by name clears it.
    pub held: bool,
}

/// A file found in the entry's game directory that no index entry accounts for
/// — dropped in by hand, so the launcher never touches it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct UntrackedFile {
    /// As it reads in the load dir; a datapack is `<world>/<file>`.
    pub name: String,
    /// Absolute, on the daemon's host — what a co-located front-end reveals.
    pub path: String,
}

/// The installed items of one kind, plus the untracked files beside them.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentListResult {
    pub items: Vec<InstalledContent>,
    pub untracked: Vec<UntrackedFile>,
    /// Sources some of `items` came from that no provider serves any more (a
    /// plugin that offered one was removed). Those items still load; they
    /// cannot be updated or re-versioned until the source returns.
    pub unavailable_sources: Vec<String>,
}

pub const LOCAL_SOURCE: &str = "file";

/// One thing to install: exactly one of `project` (a platform project,
/// optionally pinned by `version`), `url` (a project/version page URL on a
/// supported source), or `path` (a daemon-local file to import). `source`
/// overrides the batch's for this item, so one batch may mix platforms; a URL
/// always names its own source; for a `path` it picks whose match to track.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentAddItem {
    pub project: String,
    pub version: String,
    pub url: String,
    pub path: String,
    pub filename: String,
    pub source: String,
}

/// What to install: one or more items of one `kind` from one `source`,
/// installed in a single job. Items that fail are reported per item on the
/// done event; the rest of the batch proceeds.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentAddSpec {
    pub kind: ContentKind,
    pub source: String,
    pub items: Vec<ContentAddItem>,
    /// For datapacks on an instance: the save worlds to mirror into, empty
    /// meaning every world. Ignored for other kinds; a server always uses its
    /// single `level-name` world.
    pub worlds: Vec<String>,
}

/// One item of a batch that could not be installed.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentFailure {
    /// The selector as given (project slug/id, URL, or path).
    pub item: String,
    /// The resolved project title, when resolution got that far.
    pub title: String,
    /// The structured cause a front-end localizes from.
    pub error: ErrorInfo,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentAddParams {
    pub target: EntryTarget,
    #[serde(flatten)]
    pub spec: ContentAddSpec,
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentListParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
}

/// `items` names what to uninstall, resolved together so a reference matching
/// nothing removes none of them. `worlds` narrows a datapack removal to those
/// save worlds — the pack stops loading in them and its copies there go; it is
/// uninstalled outright when no world is left targeting it. Rejected for the
/// kinds that have no worlds.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentRemoveParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub items: Vec<String>,
    pub worlds: Vec<String>,
}

/// `items` empty updates every platform-sourced item of the kind; naming
/// several updates exactly those, in one job. A `path` instead updates the one
/// named local item from that file, keeping how the entry holds it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentUpdateParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub items: Vec<String>,
    pub path: String,
    pub id: String,
}

/// Enable or disable one installed item (matched by project id, slug, filename,
/// or title). Disabling drops it from the game's load dirs while keeping the
/// managed copy and provenance; enabling restores the mirror. `worlds` scopes a
/// datapack toggle to those save worlds, leaving the others as they are.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentEnableParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub item: String,
    pub enabled: bool,
    pub worlds: Vec<String>,
}

/// Hold one installed item at its version, or release it. A held item is
/// passed by "update all" and auto-update until it is released or updated by
/// name.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentHoldParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub item: String,
    pub held: bool,
}

/// The updates the daemon already knows of for one entry, across every kind.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryUpdates {
    pub target: EntryTarget,
    pub name: String,
    pub updates: Vec<ContentUpdate>,
}

/// A check found updates nothing had reported before: `fresh` counts the items
/// that gained one. Published after a check, whatever triggered it.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentUpdatesFoundEvent {
    pub fresh: u32,
}
impl Topic for ContentUpdatesFoundEvent {
    const TOPIC: &'static str = "content.updates_found";
}

/// Ask whether each platform-sourced item of the kind has a newer compatible
/// version. An answer younger than the daemon's update TTL is served without
/// asking upstream; `refresh` asks anyway. Network-bound on a miss, so a plain
/// call with a long timeout rather than a job.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentCheckUpdatesParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub refresh: bool,
}

/// One installed item's update status: its current pin against the newest
/// compatible version resolved upstream.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentUpdate {
    pub kind: ContentKind,
    pub title: String,
    pub held: bool,
    pub filename: String,
    pub project_id: String,
    pub current_version_id: String,
    pub current_version_number: String,
    pub latest_version_id: String,
    pub latest_version_number: String,
    /// True when the newest compatible version differs from the current pin.
    pub updatable: bool,
}

/// Re-pin one installed item to a specific published `version` (id or number).
/// The swap re-installs that version like an update, applying at the next
/// start/launch; runs as a content job.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentSetVersionParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub item: String,
    pub version: String,
    /// Empty keeps the item's own source.
    pub source: String,
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryContentMatchesParams {
    pub target: EntryTarget,
    pub kind: ContentKind,
    pub item: String,
}

pub struct ServerContentAdd;
impl Contract for ServerContentAdd {
    const CHANNEL: &'static str = "server.content.add";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    type Params = EntryContentAddParams;
    type Result = JobStarted;
}

impl Job for ServerContentAdd {
    type Progress = ProvisionProgress;
    type Done = ContentDone;
}

pub struct InstanceContentAdd;
impl Contract for InstanceContentAdd {
    const CHANNEL: &'static str = "instance.content.add";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    type Params = EntryContentAddParams;
    type Result = JobStarted;
}

impl Job for InstanceContentAdd {
    type Progress = ProvisionProgress;
    type Done = ContentDone;
}

pub struct ServerContentList;
impl Contract for ServerContentList {
    const CHANNEL: &'static str = "server.content.list";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    type Params = EntryContentListParams;
    type Result = ContentListResult;
}

pub struct InstanceContentList;
impl Contract for InstanceContentList {
    const CHANNEL: &'static str = "instance.content.list";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    type Params = EntryContentListParams;
    type Result = ContentListResult;
}

pub struct ServerContentRemove;
impl Contract for ServerContentRemove {
    const CHANNEL: &'static str = "server.content.remove";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryContentRemoveParams;
    type Result = Empty;
}

pub struct InstanceContentRemove;
impl Contract for InstanceContentRemove {
    const CHANNEL: &'static str = "instance.content.remove";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryContentRemoveParams;
    type Result = Empty;
}

pub struct ServerContentUpdate;
impl Contract for ServerContentUpdate {
    const CHANNEL: &'static str = "server.content.update";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    type Params = EntryContentUpdateParams;
    type Result = JobStarted;
}

impl Job for ServerContentUpdate {
    type Progress = ProvisionProgress;
    type Done = ContentDone;
}

pub struct InstanceContentUpdate;
impl Contract for InstanceContentUpdate {
    const CHANNEL: &'static str = "instance.content.update";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    type Params = EntryContentUpdateParams;
    type Result = JobStarted;
}

impl Job for InstanceContentUpdate {
    type Progress = ProvisionProgress;
    type Done = ContentDone;
}

pub struct ServerContentEnable;
impl Contract for ServerContentEnable {
    const CHANNEL: &'static str = "server.content.enable";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryContentEnableParams;
    type Result = Empty;
}

pub struct InstanceContentEnable;
impl Contract for InstanceContentEnable {
    const CHANNEL: &'static str = "instance.content.enable";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryContentEnableParams;
    type Result = Empty;
}

pub struct ServerContentCheckUpdates;
impl Contract for ServerContentCheckUpdates {
    const CHANNEL: &'static str = "server.content.check_updates";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryContentCheckUpdatesParams;
    type Result = Vec<ContentUpdate>;
}

pub struct InstanceContentCheckUpdates;
impl Contract for InstanceContentCheckUpdates {
    const CHANNEL: &'static str = "instance.content.check_updates";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryContentCheckUpdatesParams;
    type Result = Vec<ContentUpdate>;
}

pub struct ServerContentHold;
impl Contract for ServerContentHold {
    const CHANNEL: &'static str = "server.content.hold";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryContentHoldParams;
    type Result = Empty;
}

pub struct InstanceContentHold;
impl Contract for InstanceContentHold {
    const CHANNEL: &'static str = "instance.content.hold";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = EntryContentHoldParams;
    type Result = Empty;
}

/// Every server with an update the daemon already knows of, from what earlier
/// checks found. Never asks upstream, so it answers at once — and an answer
/// older than the TTL is still listed until a check replaces it.
pub struct ServerContentAvailableUpdates;
impl Contract for ServerContentAvailableUpdates {
    const CHANNEL: &'static str = "server.content.available_updates";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    type Params = Empty;
    type Result = Vec<EntryUpdates>;
}

pub struct InstanceContentAvailableUpdates;
impl Contract for InstanceContentAvailableUpdates {
    const CHANNEL: &'static str = "instance.content.available_updates";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    type Params = Empty;
    type Result = Vec<EntryUpdates>;
}

pub struct ServerContentMatches;
impl Contract for ServerContentMatches {
    const CHANNEL: &'static str = "server.content.matches";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryContentMatchesParams;
    type Result = Vec<ContentMatch>;
}

pub struct InstanceContentMatches;
impl Contract for InstanceContentMatches {
    const CHANNEL: &'static str = "instance.content.matches";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    const TIMEOUT: Duration = Duration::from_secs(120);
    type Params = EntryContentMatchesParams;
    type Result = Vec<ContentMatch>;
}

pub struct ServerContentSetVersion;
impl Contract for ServerContentSetVersion {
    const CHANNEL: &'static str = "server.content.set_version";
    const OWNERS: &'static [&'static str] =
        &[crate::naming::CONTENT_PLUGIN, crate::naming::SERVERS_PLUGIN];
    type Params = EntryContentSetVersionParams;
    type Result = JobStarted;
}

impl Job for ServerContentSetVersion {
    type Progress = ProvisionProgress;
    type Done = ContentDone;
}

pub struct InstanceContentSetVersion;
impl Contract for InstanceContentSetVersion {
    const CHANNEL: &'static str = "instance.content.set_version";
    const OWNERS: &'static [&'static str] = &[
        crate::naming::CONTENT_PLUGIN,
        crate::naming::INSTANCES_PLUGIN,
    ];
    type Params = EntryContentSetVersionParams;
    type Result = JobStarted;
}

impl Job for InstanceContentSetVersion {
    type Progress = ProvisionProgress;
    type Done = ContentDone;
}

/// What a content install, update or version change settled with. Cancelling
/// one keeps the items already installed — the batch is per-item, and each one
/// that completed is real.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct ContentDone {
    pub items: Vec<InstalledContent>,
    #[serde(default)]
    pub failures: Vec<ContentFailure>,
    /// What went ahead degraded, such as a `before-content-install` plugin that
    /// could not answer and was skipped.
    #[serde(default)]
    pub warnings: Vec<WarningInfo>,
}

pub struct ContentSources;
impl Contract for ContentSources {
    const CHANNEL: &'static str = "content.sources";
    const OWNERS: &'static [&'static str] = &[crate::naming::CONTENT_PLUGIN];
    type Params = Empty;
    type Result = Vec<ContentSource>;
}

pub struct ContentSearch;
impl Contract for ContentSearch {
    const CHANNEL: &'static str = "content.search";
    const OWNERS: &'static [&'static str] = &[crate::naming::CONTENT_PLUGIN];
    type Params = SearchQuery;
    type Result = SearchResult;
}

pub struct ContentProjectGet;
impl Contract for ContentProjectGet {
    const CHANNEL: &'static str = "content.project";
    const OWNERS: &'static [&'static str] = &[crate::naming::CONTENT_PLUGIN];
    type Params = ProjectParams;
    type Result = ContentProject;
}

pub struct ContentVersions;
impl Contract for ContentVersions {
    const CHANNEL: &'static str = "content.versions";
    const OWNERS: &'static [&'static str] = &[crate::naming::CONTENT_PLUGIN];
    type Params = VersionQuery;
    type Result = Vec<ContentVersion>;
}

pub struct ContentResolveUrl;
impl Contract for ContentResolveUrl {
    const CHANNEL: &'static str = "content.resolve_url";
    const OWNERS: &'static [&'static str] = &[crate::naming::CONTENT_PLUGIN];
    type Params = ResolveUrlParams;
    type Result = ResolvedUrl;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentInspectParams {
    pub path: String,
}

/// A local file's import classification: `valid` when installable as
/// single-file content, `kind` the detected kind (absent for a valid archive of
/// an unrecognised shape — the caller then chooses), and `reason` set when not.
#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentInspectResult {
    pub valid: bool,
    pub kind: Option<ContentKind>,
    pub filename: String,
    pub reason: String,
    pub matches: Vec<ContentMatch>,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ContentMatch {
    pub project: ContentProject,
    pub version_number: String,
}

pub struct ContentInspect;
impl Contract for ContentInspect {
    const CHANNEL: &'static str = "content.inspect";
    const OWNERS: &'static [&'static str] = &[crate::naming::CONTENT_PLUGIN];
    type Params = ContentInspectParams;
    type Result = ContentInspectResult;
}

touches_nothing!(
    ContentSources,
    ContentSearch,
    ContentProjectGet,
    ContentVersions
);

touches_target!(
    ServerContentAdd,
    InstanceContentAdd,
    ServerContentList,
    InstanceContentList,
    ServerContentRemove,
    InstanceContentRemove,
    ServerContentUpdate,
    InstanceContentUpdate,
    ServerContentEnable,
    InstanceContentEnable,
    ServerContentHold,
    InstanceContentHold,
    ServerContentCheckUpdates,
    InstanceContentCheckUpdates,
    ServerContentSetVersion,
    InstanceContentSetVersion
);

makes_nothing!(
    ServerContentAdd,
    InstanceContentAdd,
    ServerContentUpdate,
    InstanceContentUpdate,
    ServerContentSetVersion,
    InstanceContentSetVersion
);
