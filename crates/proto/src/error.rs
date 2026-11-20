//! The canonical daemon error — a structured, exhaustive value carried whole
//! across the socket. Nobody authors prose at a call site: the English text
//! (`Display`) and the coarse `code` are projections of the variant, and a
//! front-end renders its own localized string from the tag + typed fields.
//!
//! Semantic variants translate fully with their fields; operational variants
//! (`MalformedRequest`, `Io`, `Upstream`, `DownloadFailed`,
//! `Internal`) carry an unbounded English `detail` — a per-path filesystem
//! message is not localizable and is shown as secondary text under a translated
//! headline. A semantic variant never carries prose: what it would have said is
//! a closed enum a front-end words itself, and the specifics go to the log.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::content::{ContentKind, RequiredSetting};
use crate::provider::Provider;

/// A launcher entry that resolves by reference.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    #[default]
    Server,
    Instance,
}

impl fmt::Display for EntryKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            EntryKind::Server => "server",
            EntryKind::Instance => "instance",
        })
    }
}

/// The entry a verb that exists on both sides is aimed at: which side, and the
/// reference (id or name) that resolves on it. Each side has its own channel
/// (`server.rename`, `instance.rename`); the daemon takes `kind` from the
/// channel, so one that disagrees with it is refused.
#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct EntryTarget {
    pub kind: EntryKind,
    pub entry: String,
}

impl EntryTarget {
    pub fn new(kind: EntryKind, entry: impl Into<String>) -> Self {
        EntryTarget {
            kind,
            entry: entry.into(),
        }
    }
}

/// A required-or-invalid input, named so a front-end can label it.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Name,
    Project,
    Version,
    Item,
    Backup,
    Command,
    Program,
    Url,
    Path,
    Flavor,
    World,
    Address,
    Memory,
    JvmArgs,
    Retention,
    JavaVersion,
    Schedule,
    Order,
    Realm,
    ProcessId,
}

impl Field {
    /// The ways a content item names where it comes from; exactly one is given.
    pub const CONTENT_SOURCES: [Field; 3] = [Field::Project, Field::Url, Field::Path];
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Field::Name => "a name",
            Field::Project => "a project",
            Field::Version => "a version",
            Field::Item => "an item",
            Field::Backup => "a backup",
            Field::Command => "a command",
            Field::Program => "a program",
            Field::Url => "a download url",
            Field::Path => "a file path",
            Field::Flavor => "a flavor",
            Field::World => "a world",
            Field::Address => "a server address",
            Field::Memory => "memory",
            Field::JvmArgs => "jvm arguments",
            Field::Order => "a list order",
            Field::Realm => "a realm",
            Field::Retention => "a retention count",
            Field::JavaVersion => "a java version",
            Field::Schedule => "a schedule",
            Field::ProcessId => "a process id",
        })
    }
}

/// A closed reason an otherwise-present value was rejected.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    NotBoolean,
    NotWholeNumber,
    OutOfRange { min: i64, max: i64 },
    NotOneOf { values: Vec<String> },
    MemoryFormat,
    MemoryExceedsHost,
    JvmArgsPrefix,
    JavaMajor,
    AbsolutePath,
    ServerAddress,
    ListOrder,
    RealmId,
    ProcessIdCharset,
    ProcessIdReserved,
    ScheduleFormat,
    ConsoleLine,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reason::NotBoolean => f.write_str("must be true or false"),
            Reason::NotWholeNumber => f.write_str("must be a whole number"),
            Reason::OutOfRange { min, max } => write!(f, "must be between {min} and {max}"),
            Reason::NotOneOf { values } => write!(f, "must be one of: {}", values.join(", ")),
            Reason::MemoryFormat => f.write_str("memory must look like 4G or 2048M"),
            Reason::MemoryExceedsHost => {
                f.write_str("memory exceeds what this machine has installed")
            }
            Reason::JvmArgsPrefix => f.write_str("jvm arguments must start with '-'"),
            Reason::JavaMajor => f.write_str("not a valid java major version"),
            Reason::AbsolutePath => f.write_str(
                "the path must be absolute — the daemon is a separate process and does not share \
                 your working directory",
            ),
            Reason::ServerAddress => f.write_str("a server address looks like host or host:port"),
            Reason::ListOrder => {
                f.write_str("the order must name every server in the list exactly once")
            }
            Reason::RealmId => f.write_str("a realm is named by its numeric id"),
            Reason::ProcessIdCharset => {
                f.write_str("a process id may only contain letters, digits, '-', '_' and '.'")
            }
            Reason::ProcessIdReserved => {
                f.write_str("ids starting with 'server-' or 'instance-' belong to those entries")
            }
            Reason::ScheduleFormat => f.write_str(
                "a schedule is an interval of at least 5m (30m, 6h, 1d) or a daily time (04:30)",
            ),
            Reason::ConsoleLine => {
                f.write_str("a console command is one plain line of at most 1024 characters")
            }
        }
    }
}

/// A domain rule that forbids an otherwise well-formed operation.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Unsupported {
    WorldsForDatapacksOnly,
    DatapacksPerWorld,
    ModpackNotSingleFile,
    ModpackNotUpdatable,
    FileUpdatesOneItem,
    FileUpdatesLocalOnly,
    BedrockHost,
    WorldImportBedrockOnly,
}

impl fmt::Display for Unsupported {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Unsupported::WorldsForDatapacksOnly => "worlds apply to datapacks only",
            Unsupported::DatapacksPerWorld => "only datapacks are installed per world",
            Unsupported::ModpackNotSingleFile => {
                "modpack content cannot be installed as a single file"
            }
            Unsupported::ModpackNotUpdatable => {
                "this modpack came from a file, so only a newer file can update it"
            }
            Unsupported::FileUpdatesOneItem => "a file updates exactly one item",
            Unsupported::FileUpdatesLocalOnly => {
                "only a local file can be updated from a file; change a tracked item's version instead"
            }
            Unsupported::BedrockHost => {
                "Bedrock Dedicated Server is published for x86_64 Linux and Windows only"
            }
            Unsupported::WorldImportBedrockOnly => "only a Bedrock server imports a .mcworld",
        })
    }
}

/// What an archive claims to be, so a refusal can name it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ArchiveFormat {
    Zip,
    Hestia,
    Backup,
    Provider(Provider),
}

impl fmt::Display for ArchiveFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ArchiveFormat::Zip => "zip",
            ArchiveFormat::Hestia => "hestia",
            ArchiveFormat::Backup => "backup",
            ArchiveFormat::Provider(provider) => &provider.name,
        })
    }
}

/// Why an archive or a pack could not be read.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ArchiveFault {
    /// Cut short, or not a zip at all.
    NotAnArchive,
    ManifestMissing,
    ManifestMalformed,
    /// A member path that would land outside the directory it is unpacked into.
    UnsafePath,
    FormatVersion,
    ManifestType,
    NoGameVersion,
    NoComponents,
    /// The pack lists a file its source no longer publishes.
    FileUnpublished,
    /// A world archive with no `level.dat` at its root or in its one top folder.
    WorldMissing,
}

impl fmt::Display for ArchiveFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ArchiveFault::NotAnArchive => "the file is incomplete or not a zip archive",
            ArchiveFault::ManifestMissing => "its manifest is missing",
            ArchiveFault::ManifestMalformed => "its manifest is malformed",
            ArchiveFault::UnsafePath => "it holds a file path that escapes its directory",
            ArchiveFault::FormatVersion => "its format version is not supported",
            ArchiveFault::ManifestType => "its manifest is of an unsupported type",
            ArchiveFault::NoGameVersion => "it pins no Minecraft version",
            ArchiveFault::NoComponents => "it lists no components",
            ArchiveFault::FileUnpublished => "it lists a file that is not published any more",
            ArchiveFault::WorldMissing => "it holds no world (no level.dat)",
        })
    }
}

/// Why a path in an entry's file tree was refused.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum FileFault {
    /// Absolute, traversing, or reaching out of the tree through a link.
    OutsideEntry,
    AlreadyExists,
    NotADirectory,
    IsADirectory,
    /// Past the size a file is read or written whole at.
    TooLarge,
    NotText,
    /// Neither a `.zip` nor a `.tar.gz`.
    ArchiveFormat,
    /// A directory moved or copied to somewhere beneath itself.
    IntoItself,
}

impl fmt::Display for FileFault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            FileFault::OutsideEntry => "it is outside the server's directory",
            FileFault::AlreadyExists => "something with that name already exists",
            FileFault::NotADirectory => "it is not a directory",
            FileFault::IsADirectory => "it is a directory",
            FileFault::TooLarge => "it is too large to edit",
            FileFault::NotText => "it is not a text file",
            FileFault::ArchiveFormat => "it is not a .zip or .tar.gz archive",
            FileFault::IntoItself => "a directory cannot be placed inside itself",
        })
    }
}

/// The JSON kind a config key holds.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ValueKind {
    Null,
    Boolean,
    Number,
    String,
    Array,
    Object,
}

impl fmt::Display for ValueKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            ValueKind::Null => "null",
            ValueKind::Boolean => "boolean",
            ValueKind::Number => "number",
            ValueKind::String => "string",
            ValueKind::Array => "array",
            ValueKind::Object => "object",
        })
    }
}

/// An upstream service the daemon depends on.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Service {
    Mojang,
    Microsoft,
    Xbox,
    /// A service a provider owns: a loader's metadata host, a content platform.
    Provider(Provider),
    /// The community feed listing every Bedrock Dedicated Server build.
    BedrockVersions,
}

impl fmt::Display for Service {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Service::Mojang => "Mojang",
            Service::Microsoft => "Microsoft",
            Service::Xbox => "Xbox",
            Service::Provider(provider) => &provider.name,
            Service::BedrockVersions => "the Bedrock version feed",
        })
    }
}

/// The filesystem action an `Io` failure was performing.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum IoOp {
    Create,
    Read,
    Write,
    Remove,
    Move,
    Copy,
    Open,
    Link,
    Unlink,
    Extract,
}

impl fmt::Display for IoOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            IoOp::Create => "create",
            IoOp::Read => "read",
            IoOp::Write => "write",
            IoOp::Remove => "remove",
            IoOp::Move => "move",
            IoOp::Copy => "copy",
            IoOp::Open => "open",
            IoOp::Link => "link",
            IoOp::Unlink => "unlink",
            IoOp::Extract => "extract",
        })
    }
}

/// What there was nothing to do.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum Task {
    Install,
    Modify,
    BackUp,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Task::Install => "install",
            Task::Modify => "change",
            Task::BackUp => "back up",
        })
    }
}

/// The one daemon error type — every failure the socket surfaces. The `kind`
/// tag is the wire discriminant; front-ends switch on it exhaustively.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ErrorInfo {
    // --- validation ---
    FieldRequired {
        field: Field,
    },
    FieldsRequired {
        fields: Vec<Field>,
    },
    InvalidValue {
        field: Field,
        reason: Reason,
    },
    MutuallyExclusive {
        options: Vec<Field>,
    },
    NothingToDo {
        what: Task,
    },
    EulaRequired,
    UnsupportedOperation {
        reason: Unsupported,
    },
    /// What an entry can take is a property of its side *and* its flavor — a
    /// paper server takes plugins where a fabric one takes mods — so the
    /// accepted set travels with the refusal rather than being spelled out in
    /// a sentence that goes stale when a flavor is added.
    ContentKindRejected {
        entry: EntryKind,
        flavor: String,
        requested: ContentKind,
        accepts: Vec<ContentKind>,
    },
    /// A flavor needs something installed that Hestia cannot install itself
    /// (Spigot and CraftBukkit are compiled on the machine, which needs Git).
    /// Carries where to get it, so no front-end has to know.
    MissingRequirement {
        flavor: String,
        name: String,
        url: String,
    },
    TextureNotPng,
    TextureSizeUnsupported {
        width: u32,
        height: u32,
    },
    /// Not a PNG, JPEG, WebP or GIF, judged by its bytes.
    IconNotAnImage,
    IconTooLarge {
        megabytes: u64,
    },
    /// A launch asked to join a world or server directly, but the game only
    /// learned the Quick Play arguments in 1.20 — an older client would ignore
    /// them and open to the title screen, which is not what was asked for.
    QuickPlayUnsupported {
        version: String,
    },

    // --- not found ---
    EntryNotFound {
        entry: EntryKind,
        reference: String,
    },
    ProcessNotFound {
        id: String,
    },
    BackupNotFound {
        reference: String,
    },
    ContentNotFound {
        reference: String,
    },
    SkinNotFound {
        key: String,
    },
    WorldNotFound {
        world: String,
    },
    /// No entry of the instance's multiplayer list (`servers.dat`) matches, by
    /// name or by address.
    ServerListEntryNotFound {
        reference: String,
    },
    AccountNotFound {
        reference: String,
    },
    VersionNotFound {
        reference: String,
    },
    TaskNotFound {
        id: String,
    },
    /// No file or directory at `path` in the entry's tree.
    FileNotFound {
        path: String,
    },
    FileRejected {
        path: String,
        reason: FileFault,
    },
    ConfigKeyUnknown {
        key: String,
    },
    ConfigKeyUnset {
        key: String,
    },
    /// A Java-only setting asked of a server that does not run on Java.
    ConfigKeyNotApplicable {
        key: String,
    },
    ConfigTypeMismatch {
        key: String,
        expected: ValueKind,
    },
    /// The value is the right JSON kind but not one the key accepts.
    ConfigRejected {
        key: String,
    },
    ConfigInvalid {
        key: String,
        reason: Reason,
    },
    /// A hardcore server pins `key` to `value`; hardcore has to go first.
    HardcoreLocked {
        key: String,
        value: String,
    },
    /// Hardcore was asked for while these `server.properties` settings forbid it.
    HardcoreRequires {
        settings: Vec<String>,
    },

    // --- conflict ---
    AlreadyExists {
        entry: EntryKind,
        name: String,
    },
    PortUnavailable {
        port: u16,
    },

    // --- state ---
    EntryRunning {
        entry: EntryKind,
        name: String,
    },
    /// A concurrent session was asked for while `instance.multi-session` is
    /// off. Distinct from `EntryRunning`: nothing is in the way, the capability
    /// is simply switched off, and the fix is a setting rather than a stop.
    MultiSessionDisabled {
        name: String,
    },
    NotRunning {
        entry: EntryKind,
        name: String,
    },
    /// A restart's stop outlasted the daemon's patience; the entry may still
    /// be running, and nothing was started.
    StopTimedOut {
        name: String,
    },
    Provisioning {
        name: String,
    },
    UpdateInProgress {
        name: String,
    },
    ContentInProgress {
        name: String,
    },
    BackupInProgress {
        name: String,
    },
    ExportInProgress {
        name: String,
    },
    CreateInProgress,
    /// A server, game session or job is running, so the daemon cannot restart
    /// onto a new data home.
    WorkRunning,
    JavaInstallInProgress {
        major: i32,
    },
    /// No provider of the kind asked for (flavor, content source, pack format,
    /// Java distribution) is called `name`; `available` are the full ids that
    /// are.
    ProviderUnknown {
        name: String,
        available: Vec<String>,
    },
    /// A bare provider name that several plugins provide and no official one
    /// settles; `candidates` are the full ids to choose from.
    ProviderAmbiguous {
        name: String,
        candidates: Vec<String>,
    },

    // --- auth ---
    SignInRequired,
    SessionExpired {
        reference: String,
    },
    LoginDeclined,
    LoginTimedOut,

    // --- content / modpack ---
    NotAModpack {
        reference: String,
    },
    ModpackInvalid {
        reason: ArchiveFault,
    },
    /// The pack pins a mod loader this launcher has no flavor for. Carried as
    /// the loader's own name, since the set of shipped flavors moves.
    ModpackLoaderUnsupported {
        loader: String,
    },
    /// The pack targets a different game version or loader than the entry it
    /// was aimed at. Both are baked into the entry's resolved profile, so the
    /// pack cannot be installed there — a new entry has to be created instead.
    /// The entry is not named: the caller named it in the request, and a fifth
    /// string here would make `ErrorInfo` large enough to be worth boxing at
    /// every call site that returns one.
    // The enum's `rename_all` renames variants, not the fields inside one, so a
    // multi-word field here needs its own attribute or it ships snake_case.
    #[serde(rename_all = "camelCase")]
    ModpackEntryMismatch {
        entry: EntryKind,
        flavor: String,
        game_version: String,
        pack_flavor: String,
        pack_game_version: String,
    },
    /// An update was handed a file holding another pack than the entry runs.
    ModpackDifferentPack {
        installed: String,
        given: String,
    },
    /// An entry with no pack was asked to update or remove one.
    ModpackNotInstalled {
        entry: EntryKind,
        name: String,
    },
    UnsupportedContentUrl {
        url: String,
    },

    // --- import / export ---
    /// The archive carries no marker file for any format hestia imports. Named
    /// by filename rather than full path: the caller chose the file and the
    /// path is theirs, but the name is what identifies it in a message.
    ArchiveUnrecognised {
        filename: String,
    },
    /// The archive cannot be read as what it claims to be.
    ArchiveInvalid {
        format: ArchiveFormat,
        reason: ArchiveFault,
    },
    /// The archive pins a loader this launcher has no flavor for.
    ArchiveUnsupported {
        loader: String,
    },
    /// The archive was written by a newer hestia than this one reads.
    ArchiveTooNew {
        format: ArchiveFormat,
        schema: u32,
    },
    ContentKindMismatch {
        title: String,
        actual: ContentKind,
        expected: ContentKind,
    },
    /// No content source is registered, so a request that names none has none
    /// to default to.
    NoContentSource,
    /// A Bedrock pack whose manifest declares a module a server cannot load
    /// (a skin pack, a world template, client data).
    ContentPackUnsupported {
        name: String,
        module: String,
    },
    /// A Marketplace pack: its contents are encrypted and cannot be read.
    ContentPackEncrypted {
        name: String,
    },
    /// A registered source that cannot serve requests as configured. `setting`
    /// names the one it waits on, so a front-end can point at where to set it.
    ContentSourceUnavailable {
        source: String,
        setting: Option<RequiredSetting>,
    },
    /// The source catalogues content for another edition of the game.
    ContentSourceEdition {
        source: String,
    },
    /// The source lists the file but publishes no download for it: CurseForge
    /// lets an author opt out of third-party distribution. Nothing to retry —
    /// the file has to come from the project page by hand.
    ContentDownloadBlocked {
        title: String,
        source: String,
    },

    // --- sync ---
    /// Turning a unit on has to start the shared copy from *someone's*, and
    /// more than one instance holds that file. Letting the launcher pick is how
    /// settings go missing quietly, so the choice is refused back to the caller
    /// with the instances it could have meant.
    SyncSourceRequired {
        unit: crate::sync::SyncUnit,
        candidates: Vec<String>,
    },
    /// An edit to a shared copy nobody reads: the unit is off in the catalogue.
    SyncUnitDisabled {
        unit: crate::sync::SyncUnit,
    },

    // --- plugins ---
    PluginNotFound {
        plugin: String,
    },
    PluginDisabled {
        plugin: String,
    },
    PluginRequired {
        plugin: String,
        dependents: Vec<String>,
    },
    PluginBusy {
        plugin: String,
    },
    /// A plugin's hook stopped what was about to happen (a server start, an
    /// instance launch, a content install). `hook` names it as the plugin's
    /// package does; `reason` is the plugin's own text, capped and free of
    /// control characters before it reaches here.
    HookVetoed {
        plugin: String,
        hook: String,
        reason: String,
    },
    /// A plugin declared in `[dependencies]` is not installed, or not at a
    /// version the range accepts.
    PluginMissingDependency {
        plugin: String,
        dependency: String,
        range: String,
    },
    /// A built-in's start-up failed; `detail` is its English reason.
    PluginFailed {
        plugin: String,
        detail: String,
    },
    /// A package that cannot be installed; `detail` is its English reason.
    PluginInvalid {
        detail: String,
    },
    /// The id is installed already, or a built-in's.
    PluginExists {
        plugin: String,
    },
    /// The package no longer derives the grant the user approved.
    PluginChanged {
        plugin: String,
    },
    /// A built-in plugin ships with Hestia and cannot be removed, only disabled.
    PluginBuiltin {
        plugin: String,
    },
    /// A job a plugin started on a built-in's channel was cancelled before it
    /// finished.
    JobCancelled {
        channel: String,
    },
    /// A repository, its signed index or a package of it was refused; `detail`
    /// is the English reason.
    PluginUntrusted {
        detail: String,
    },
    /// A plugin installed from a directory needs `plugins.developer` to install or run.
    PluginDeveloperMode,
    PluginRepositoryNotFound {
        repository: String,
    },
    PluginRepositoryExists {
        repository: String,
    },
    PluginReleaseNotFound {
        repository: String,
        plugin: String,
    },
    /// The plugin was installed from a directory, so no repository updates it.
    PluginNotFromRepository {
        plugin: String,
    },
    PluginUpToDate {
        plugin: String,
    },
    /// An id of a plugin or repository must be lowercase letters, digits and `-`.
    PluginIdInvalid {
        id: String,
    },
    /// A plugin reached for an entry outside the `entries` scope the user approved.
    EntryOutOfScope {
        plugin: String,
        entry: String,
    },
    /// A plugin called a channel only a person may: the registry's own.
    PersonOnly {
        channel: String,
    },

    // --- protocol ---
    UnknownChannel {
        channel: String,
    },
    MalformedRequest {
        detail: String,
    },
    IncompatibleVersion {
        got: i64,
        want: i64,
    },

    // --- operational (unbounded English `detail`) ---
    Io {
        operation: IoOp,
        detail: String,
    },
    /// The request never left the machine. Distinct from `Upstream`, where the
    /// service answered and the answer was a failure: only this one means "try
    /// again when you are back online".
    Offline {
        /// Absent for a plain file download, aimed at whatever URL a profile named.
        service: Option<Service>,
    },
    /// Nothing was attempted: the user pinned `network.offline`. Its own variant
    /// rather than a flag on `Offline` because the remedy is different — a
    /// setting to turn off, not a connection to wait for.
    OfflineMode,
    Upstream {
        service: Service,
        detail: String,
    },
    DownloadFailed {
        detail: String,
    },
    Internal {
        detail: String,
    },
}

/// A neutral fallback so structs embedding an `ErrorInfo` can keep the file's
/// defensive `#[serde(default)]` — never authored deliberately.
impl Default for ErrorInfo {
    fn default() -> Self {
        ErrorInfo::Internal {
            detail: String::new(),
        }
    }
}

/// The error codes a client branches on.
pub mod code {
    pub const NOT_FOUND: &str = "not_found";
    pub const UNAUTHORIZED: &str = "unauthorized";
    pub const BAD_REQUEST: &str = "bad_request";
    pub const FORBIDDEN: &str = "forbidden";
}

impl ErrorInfo {
    /// The coarse category this variant answers with.
    pub fn code(&self) -> &'static str {
        use ErrorInfo::*;
        match self {
            EntryNotFound { .. }
            | ProcessNotFound { .. }
            | BackupNotFound { .. }
            | ContentNotFound { .. }
            | SkinNotFound { .. }
            | WorldNotFound { .. }
            | ServerListEntryNotFound { .. }
            | AccountNotFound { .. }
            | VersionNotFound { .. }
            | FileNotFound { .. }
            | TaskNotFound { .. }
            | PluginNotFound { .. }
            | PluginRepositoryNotFound { .. }
            | PluginReleaseNotFound { .. }
            | ConfigKeyUnknown { .. }
            | ConfigKeyUnset { .. } => code::NOT_FOUND,
            SignInRequired | SessionExpired { .. } | LoginDeclined | LoginTimedOut => {
                code::UNAUTHORIZED
            }
            EntryOutOfScope { .. } | PersonOnly { .. } => code::FORBIDDEN,
            UnknownChannel { .. } => "unknown_channel",
            IncompatibleVersion { .. } => "version_mismatch",
            Offline { .. } | OfflineMode => "offline",
            Io { .. }
            | Upstream { .. }
            | DownloadFailed { .. }
            | StopTimedOut { .. }
            | PluginFailed { .. }
            | HookVetoed { .. }
            | JobCancelled { .. }
            | Internal { .. } => "handler_error",
            _ => code::BAD_REQUEST,
        }
    }

    /// The next step a person can take, for the few failures that have one a
    /// message does not already give. Secondary text under the headline, and
    /// derived from the variant on each side, never carried on the wire: a
    /// front-end words its own from the same tag.
    pub fn hint(&self) -> Option<String> {
        use ErrorInfo::*;
        let hint = match self {
            SignInRequired => "run `hestia account login`".to_string(),
            SessionExpired { .. } => "run `hestia account login` to sign in again".to_string(),
            MultiSessionDisabled { .. } => {
                "run `hestia config set instance.multi-session true`".to_string()
            }
            OfflineMode => "run `hestia config set network.offline false`".to_string(),
            PluginDisabled { plugin } => format!("run `hestia plugin enable {plugin}`"),
            HookVetoed { plugin, .. } => format!("run `hestia plugin disable {plugin}` to stop it"),
            _ => return None,
        };
        Some(hint)
    }
}

impl fmt::Display for ErrorInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use ErrorInfo::*;
        match self {
            FieldRequired { field } => write!(f, "{field} is required"),
            FieldsRequired { fields } => {
                let joined = fields
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(" and ");
                write!(f, "{joined} are required")
            }
            InvalidValue { reason, .. } => write!(f, "{reason}"),
            MutuallyExclusive { options } => {
                let joined = options
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "choose exactly one of: {joined}")
            }
            NothingToDo { what } => write!(f, "nothing to {what}"),
            EulaRequired => write!(f, "accept the EULA to create a server"),
            UnsupportedOperation { reason } => write!(f, "{reason}"),
            ContentKindRejected {
                entry,
                flavor,
                requested,
                accepts,
            } => {
                let taken = accepts
                    .iter()
                    .map(|k| format!("{k}s"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let taken = if taken.is_empty() {
                    "no content".to_string()
                } else {
                    taken
                };
                write!(
                    f,
                    "a {flavor} {entry} cannot take {requested}s — it takes {taken}"
                )
            }
            MissingRequirement { flavor, name, url } => write!(
                f,
                "a {flavor} server is built on this computer, and that needs {name}, \
                 which Hestia cannot install for you — get it from {url}, then try again"
            ),
            TextureNotPng => write!(f, "the skin texture is not a PNG file"),
            TextureSizeUnsupported { width, height } => write!(
                f,
                "a skin texture must be 64×64 (or the legacy 64×32), got {width}×{height}"
            ),
            IconNotAnImage => write!(f, "an icon must be a PNG, JPEG, WebP or GIF image"),
            IconTooLarge { megabytes } => write!(f, "an icon must be at most {megabytes} MB"),
            QuickPlayUnsupported { version } => write!(
                f,
                "joining a world or server on launch needs Minecraft 1.20 or newer; this instance \
                 runs {version}"
            ),
            EntryNotFound { entry, reference } => write!(f, "no {entry} matches '{reference}'"),
            ProcessNotFound { id } => write!(f, "no process '{id}'"),
            BackupNotFound { reference } => write!(f, "no backup matches '{reference}'"),
            ContentNotFound { reference } => {
                write!(f, "no installed content matches '{reference}'")
            }
            SkinNotFound { key } => write!(f, "no skin matches '{key}'"),
            WorldNotFound { world } => write!(f, "no world '{world}' in this instance"),
            ServerListEntryNotFound { reference } => write!(
                f,
                "no server named '{reference}' in this instance's multiplayer list"
            ),
            AccountNotFound { reference } => write!(f, "no account matches '{reference}'"),
            VersionNotFound { reference } => write!(f, "no version matches '{reference}'"),
            TaskNotFound { id } => write!(f, "no scheduled task '{id}'"),
            FileNotFound { path } => write!(f, "no file or directory at '{path}'"),
            FileRejected { path, reason } => write!(f, "'{path}' was refused: {reason}"),
            ConfigKeyUnknown { key } => write!(f, "unknown config key '{key}'"),
            ConfigKeyUnset { key } => write!(f, "'{key}' is not set"),
            ConfigKeyNotApplicable { key } => {
                write!(f, "'{key}' only applies to servers that run on Java")
            }
            ConfigTypeMismatch { key, expected } => write!(f, "{key} expects a {expected}"),
            ConfigRejected { key } => write!(f, "invalid value for {key}"),
            ConfigInvalid { key, reason } => write!(f, "invalid value for {key}: {reason}"),
            HardcoreLocked { key, value } => write!(
                f,
                "{key} is locked to '{value}' while hardcore is enabled; disable hardcore first"
            ),
            HardcoreRequires { settings } => write!(
                f,
                "hardcore requires {}; set them first",
                settings.join(" and ")
            ),
            AlreadyExists { entry, name } => write!(f, "a {entry} named '{name}' already exists"),
            PortUnavailable { port } => write!(f, "port {port} is unavailable"),
            EntryRunning { name, .. } => write!(f, "{name} is running — stop it first"),
            MultiSessionDisabled { name } => write!(
                f,
                "{name} is already running — running several sessions at once is off"
            ),
            NotRunning { name, .. } => write!(f, "{name} is not running"),
            StopTimedOut { name } => write!(f, "{name} did not stop in time"),
            Provisioning { name } => write!(f, "{name} is still being set up"),
            UpdateInProgress { name } => write!(f, "{name} is being updated"),
            ContentInProgress { name } => write!(f, "{name} has a content change in progress"),
            BackupInProgress { name } => {
                write!(f, "{name} has a backup or restore in progress")
            }
            ExportInProgress { name } => write!(f, "{name} is being exported"),
            CreateInProgress => write!(f, "that server is already being created"),
            WorkRunning => write!(f, "a server, game session or job is running — stop it first"),
            JavaInstallInProgress { major } => {
                write!(f, "java {major} is already being installed")
            }
            ProviderUnknown { name, available } if available.is_empty() => {
                write!(f, "nothing called '{name}' is installed")
            }
            ProviderUnknown { name, available } => write!(
                f,
                "nothing called '{name}' is installed; choose one of: {}",
                available.join(", ")
            ),
            ProviderAmbiguous { name, candidates } => write!(
                f,
                "'{name}' is provided by more than one plugin; use one of: {}",
                candidates.join(", ")
            ),
            SignInRequired => write!(f, "sign in with a Microsoft account first"),
            SessionExpired { reference } => {
                write!(f, "your sign-in for '{reference}' expired")
            }
            LoginDeclined => write!(f, "the sign-in was declined"),
            LoginTimedOut => write!(f, "the sign-in timed out — try again"),
            NotAModpack { reference } => write!(f, "'{reference}' is not a modpack"),
            ModpackInvalid { reason } => write!(f, "this modpack could not be read: {reason}"),
            ModpackLoaderUnsupported { loader } => {
                write!(
                    f,
                    "this modpack needs the {loader} loader, which hestia does not have"
                )
            }
            ModpackEntryMismatch {
                entry,
                flavor,
                game_version,
                pack_flavor,
                pack_game_version,
            } => write!(
                f,
                "this modpack is for {pack_flavor} {pack_game_version}, but that {entry} is \
                 {flavor} {game_version} — create a new {entry} from the pack instead"
            ),
            ModpackDifferentPack { installed, given } => write!(
                f,
                "that file is the pack '{given}', not '{installed}' — confirm replacing the pack to proceed"
            ),
            ModpackNotInstalled { entry, name } => {
                write!(f, "{entry} '{name}' was not built from a modpack")
            }
            UnsupportedContentUrl { url } => {
                write!(
                    f,
                    "'{url}' is not a project URL on a supported content source"
                )
            }
            ArchiveUnrecognised { filename } => write!(
                f,
                "'{filename}' is not an instance hestia can import — it carries no hestia \
                 manifest and no installed pack format reads it"
            ),
            ArchiveInvalid { format, reason } => {
                write!(f, "this {format} archive could not be read: {reason}")
            }
            ArchiveUnsupported { loader } => write!(
                f,
                "this archive needs the {loader} loader, which hestia does not have"
            ),
            ArchiveTooNew { format, schema } => write!(
                f,
                "this {format} archive was written by a newer hestia (schema {schema}) — \
                 update hestia to read it"
            ),
            ContentKindMismatch {
                title,
                actual,
                expected,
            } => write!(f, "'{title}' is {actual} content, not {expected}"),
            NoContentSource => f.write_str("no content source is installed"),
            ContentPackUnsupported { name, module } => write!(
                f,
                "'{name}' is a {module} pack, which a server cannot load"
            ),
            ContentPackEncrypted { name } => {
                write!(f, "'{name}' is encrypted and cannot be installed")
            }
            ContentSourceUnavailable { source, setting } => match setting {
                None => write!(f, "the {source} content source is not configured"),
                Some(RequiredSetting { plugin, key }) => write!(
                    f,
                    "the {source} content source needs the {key} setting of the {plugin} plugin"
                ),
            },
            ContentSourceEdition { source } => {
                write!(f, "{source} has no content for this edition of the game")
            }
            ContentDownloadBlocked { title, source } => write!(
                f,
                "'{title}' cannot be downloaded through the {source} API — \
                 get the file from its project page and import it"
            ),
            SyncSourceRequired { unit, candidates } => write!(
                f,
                "name the instance to start {unit} from: {}",
                candidates.join(", ")
            ),
            SyncUnitDisabled { unit } => {
                write!(f, "{unit} is not shared between your instances")
            }
            PluginNotFound { plugin } => write!(f, "no plugin '{plugin}'"),
            PluginDisabled { plugin } => write!(f, "plugin '{plugin}' is disabled"),
            PluginRequired { plugin, dependents } => write!(
                f,
                "plugin '{plugin}' is required by {}",
                dependents.join(", ")
            ),
            PluginBusy { plugin } => write!(f, "plugin '{plugin}' has work running"),
            HookVetoed {
                plugin,
                hook,
                reason,
            } => write!(f, "plugin '{plugin}' stopped it at {hook}: {reason}"),
            PluginMissingDependency {
                plugin,
                dependency,
                range,
            } => write!(f, "plugin '{plugin}' needs '{dependency}' {range}, which is not installed at a version it accepts"),
            PluginFailed { plugin, detail } => {
                write!(f, "plugin '{plugin}' failed to start: {detail}")
            }
            PluginInvalid { detail } => write!(f, "cannot install the plugin: {detail}"),
            PluginUntrusted { detail } => write!(f, "plugin not trusted: {detail}"),
            PluginDeveloperMode => write!(
                f,
                "a plugin installed from a directory needs developer mode: \
                 `hestia config set plugins.developer true`"
            ),
            PluginRepositoryNotFound { repository } => write!(f, "no repository '{repository}'"),
            PluginRepositoryExists { repository } => {
                write!(f, "repository '{repository}' is already added")
            }
            PluginReleaseNotFound { repository, plugin } => {
                write!(f, "repository '{repository}' lists no release of '{plugin}'")
            }
            PluginNotFromRepository { plugin } => {
                write!(f, "plugin '{plugin}' was not installed from a repository")
            }
            PluginUpToDate { plugin } => write!(f, "plugin '{plugin}' is up to date"),
            PluginIdInvalid { id } => write!(
                f,
                "'{id}' is not a valid id: use lowercase letters, digits and '-'"
            ),
            PersonOnly { channel } => write!(f, "'{channel}' is for a person to call"),
            EntryOutOfScope { plugin, entry } => {
                write!(f, "plugin '{plugin}' may not reach '{entry}'")
            }
            PluginExists { plugin } => write!(f, "plugin '{plugin}' is already installed"),
            PluginChanged { plugin } => {
                write!(f, "plugin '{plugin}' changed since it was approved")
            }
            PluginBuiltin { plugin } => {
                write!(f, "plugin '{plugin}' is built in and cannot be removed")
            }
            JobCancelled { channel } => write!(f, "the {channel} job was cancelled"),
            UnknownChannel { channel } => write!(f, "unknown channel: {channel}"),
            MalformedRequest { detail } => write!(f, "malformed request: {detail}"),
            IncompatibleVersion { got, want } => {
                write!(
                    f,
                    "unsupported protocol version {got}; this daemon speaks version {want}"
                )
            }
            Io { operation, detail } => write!(f, "could not {operation}: {detail}"),
            Offline {
                service: Some(service),
            } => {
                write!(f, "{service} is unreachable — you appear to be offline")
            }
            Offline { service: None } => {
                write!(f, "the download could not start — you appear to be offline")
            }
            OfflineMode => write!(f, "hestia is in offline mode"),
            Upstream { service, detail } => write!(f, "{service} request failed: {detail}"),
            DownloadFailed { detail } => write!(f, "download failed: {detail}"),
            Internal { detail } => write!(f, "{detail}"),
        }
    }
}

impl std::error::Error for ErrorInfo {}
