export type Account = { id: string, name: string, active: boolean, };

export type Arch = "x64" | "x86" | "arm64";

export type Blocked = { name: string, url: string, };

export type BodyFormat = "markdown" | "html";

export type Cape = { id: string, name: string, texture: string, equipped: boolean, };

export type Category = { id: string, name: string, group: string | null, };

export type Channel = "release" | "beta" | "alpha";

export type ContentFile = { fileName: string, name: string, enabled: boolean, size: number, source: ContentSource | null, sources: Array<ContentSource>, };

export type ContentKind = "mod" | "plugin" | "resource_pack" | "shader_pack" | "data_pack" | "world" | "modpack";

export type ContentSource = { provider: ProviderId, projectId: string, versionId: string, title: string, version: string, iconUrl: string | null, url: string, };

export type ContentTarget = { gameVersion?: string, loaders?: Array<string>, };

export type ContentUpdate = { fileName: string, version: ProjectVersion, };

export type Environment = "client" | "server";

export type ErrorPayload = { code: string, params?: { [key in string]: string }, detail: string, };

export type ExportEntry = { path: string, size: number, };

export type ExportFormat = { id: string, name: string, extension: string, versioned: boolean, };

export type ExportRequest = { format: string, dest: string, include: Array<string>, name: string, version: string, };

export type ExportTree = { entries: Array<ExportEntry>, unchecked: Array<string>, };

export type ExportedEvent = { id: string, path: string, linksFailed: boolean, };

export type Folder = { kind: ContentKind, world?: string, };

export type GameVersion = { id: string, kind: VersionKind, released: string, };

export type IconChoice = { "kind": "generated", background: string, symbol: string, } | { "kind": "image", png: string, };

export type ImportCandidate = { folder: string, name: string, gameVersion: string | null, loader: LoaderKind | null, loaderName: string | null, loaderVersion: string | null, icon: IconChoice | null, memoryMax: number | null, jvmArgs: Array<string> | null, resolution: Resolution | null, pack: InstallRequest | null, };

export type ImportSource = { id: string, name: string | null, root: string | null, };

export type Imported = { name: string, kind: ContentKind, source: ContentSource | null, };

export type InstallEvent = { id: RuntimeId, } & ({ "state": "running", done: number, total: number, } | { "state": "completed", runtime: Runtime, } | { "state": "failed", error: ErrorPayload, });

export type InstallPlannedEvent = { instanceId: string, projectId: string, items: Array<Planned>, };

export type InstallProgressEvent = { instanceId: string, projectId: string, done: number, total: number, };

export type InstallReport = { installed: Array<string>, missing: Array<string>, };

export type InstallRequest = { provider: ProviderId, projectId: string, versionId?: string, };

export type InstallStatus = { "state": "running", done: number, total: number, } | { "state": "completed", runtime: Runtime, } | { "state": "failed", error: ErrorPayload, };

export type Instance = { id: string, name: string, gameVersion: string, loader: LoaderKind, loaderVersion: string | null, javaRuntime: RuntimeId | null, memoryMax: number | null, jvmArgs: Array<string> | null, resolution: Resolution | null, createdAt: string, lastPlayedAt: string | null, icon: InstanceIcon | null, };

export type InstanceIcon = { "kind": "generated", background: string, symbol: string, } | { "kind": "image", key: string, };

export type InstanceStatus = { "state": "idle" } | { "state": "resolving" } | { "state": "java", done: number, total: number, } | { "state": "downloading", done: number, total: number, } | { "state": "processing", done: number, total: number, } | { "state": "copying", done: number, total: number, } | { "state": "exporting", done: number, total: number, } | { "state": "starting" } | { "state": "running", pid: number | null, offline: boolean, memoryMax: number | null, warnings: Array<LaunchWarning>, } | { "state": "exited", code: number | null, } | { "state": "failed", error: ErrorPayload, };

export type InstanceSync = { kind: SyncKind, included: boolean, };

export type InstanceUpdate = { name: string, gameVersion: string, loader: LoaderKind, loaderVersion: string | null, javaRuntime: RuntimeId | null, memoryMax: number | null, jvmArgs: Array<string> | null, resolution: Resolution | null, };

export type JavaUpdate = { runtime: RuntimeId, installed: string, available: Release, };

export type JoinedEvent = { instanceId: string, };

export type KeyStatus = { builtIn: boolean, custom: boolean, url: string, };

export type LaunchOptions = { account?: string, quickPlay?: QuickPlay, };

export type LaunchWarning = { "kind": "java_mismatch", expected: number, found: number, } | { "kind": "sync_skipped", sync: SyncKind, };

export type LoaderInfo = { id: LoaderKind, name: string, hasVersions: boolean, };

export type LoaderKind = "vanilla" | "fabric" | "quilt" | "forge" | "neoforge";

export type LoaderVersion = { id: string, stable: boolean, };

export type LogEvent = { id: string, lines: Array<LogLine>, };

export type LogLevel = "trace" | "debug" | "info" | "warn" | "error" | "fatal";

export type LogLine = { stream: LogStream, level: LogLevel | null, time: number | null, thread: string | null, message: string, };

export type LogStream = "stdout" | "stderr";

export type Modpack = { name: string, version: string, provider: ProviderId | null, projectId: string | null, versionId: string | null, iconUrl: string | null, url: string | null, blocked: Array<Blocked>, };

export type MoveStatus = { "state": "running", done: number, total: number, } | { "state": "failed", error: ErrorPayload, } | { "state": "moved", error: ErrorPayload, };

export type NewInstance = { name: string, gameVersion: string, loader: LoaderKind, loaderVersion: string | null, icon: IconChoice | null, };

export type NewServer = { name: string, address: string, resourcePacks: ResourcePackPolicy, };

export type PackLinkFailedEvent = { id: string, error: ErrorPayload, };

export type Page = { page: number, pageSize: number, };

export type PageInfo = { page: number, pageSize: number, totalItems: number, totalPages: number, };

export type Paginated<T> = { data: Array<T>, pagination: PageInfo, };

export type Planned = { projectId: string, title: string, iconUrl: string | null, version: string, };

export type PlayerLook = { variant: SkinVariant, texture: string, cape: string | null, };

export type PlayerProfile = { uuid: string, name: string, };

export type PresenceInfo = { settings: PresenceSettings, detection: boolean, };

export type PresenceSettings = { enabled: boolean, style: PresenceStyle, details: boolean, };

export type PresenceStyle = "minecraft" | "hestia";

export type Project = { provider: ProviderId, kind: ContentKind, id: string, reference: string, title: string, summary: string, author: string | null, iconUrl: string | null, downloads: number, url: string, };

export type ProjectDetails = { body: string, format: BodyFormat, sourceUrl: string | null, issuesUrl: string | null, wikiUrl: string | null, discordUrl: string | null, categories: Array<string>, followers: number | null, updated: string | null, license: string | null, };

export type ProjectVersion = { provider: ProviderId, projectId: string, id: string, number: string, channel: Channel, published: string, gameVersions: Array<string>, loaders: Array<string>, file: VersionFile, serverPack: VersionFile | null, };

export type ProviderId = string;

export type ProviderInfo = { id: ProviderId, name: string, kinds: Array<ContentKind>, sorts: Array<Sort>, environment: boolean, key: KeyStatus | null, };

export type QuickPlay = { "kind": "world", name: string, } | { "kind": "server", address: string, };

export type QuickPlaySupport = { world: boolean, server: boolean, };

export type RecentPlay = { instanceId: string, target: QuickPlay, name: string, icon: string | null, lastPlayed: string, };

export type Release = { id: RuntimeId, vendor: Vendor, major: number, version: string, revision: string, };

export type RelocateMode = "switch" | "move";

export type Relocation = { from: string, to: string, };

export type Resolution = { width: number, height: number, };

export type ResourcePackPolicy = "prompt" | "enabled" | "disabled";

export type RunsOn = { gameVersion: string, loader: LoaderKind, };

export type Runtime = { id: RuntimeId, source: RuntimeSource, major: number, version: string, vendor: string, arch: Arch, executable: string, };

export type RuntimeId = string;

export type RuntimeSource = { "kind": "managed", "vendor": Vendor } | { "kind": "custom" } | { "kind": "detected" };

export type SavedServer = { name: string, address: string, icon: string | null, resourcePacks: ResourcePackPolicy, lastJoined: string | null, };

export type Scheduled = { to: string, mode: RelocateMode, };

export type Screenshot = { instanceId: string, fileName: string, takenAt: string, size: number, };

export type SearchQuery = { provider: ProviderId, kinds: Array<ContentKind>, text: string, target: ContentTarget, sort: Sort, categories: Array<Array<string>>, environment: Environment | null, page: Page, };

export type SharedOption = { key: string, value: string, synced: boolean, };

export type Skin = { key: string, name: string, variant: SkinVariant, texture: string, source: string, equipped: boolean, };

export type SkinVariant = "classic" | "slim";

export type Sort = "relevance" | "downloads" | "follows" | "newest" | "updated";

export type StatusEvent = { id: string, } & ({ "state": "idle" } | { "state": "resolving" } | { "state": "java", done: number, total: number, } | { "state": "downloading", done: number, total: number, } | { "state": "processing", done: number, total: number, } | { "state": "copying", done: number, total: number, } | { "state": "exporting", done: number, total: number, } | { "state": "starting" } | { "state": "running", pid: number | null, offline: boolean, memoryMax: number | null, warnings: Array<LaunchWarning>, } | { "state": "exited", code: number | null, } | { "state": "failed", error: ErrorPayload, });

export type StorageInfo = { home: string, source: StorageSource, defaultHome: string, relocation: Relocation | null, scheduled: Scheduled | null, };

export type StorageSource = "env" | "pointer" | "default";

export type SyncKind = "options" | "servers" | "commands" | "hotbars" | "resource_packs";

export type SyncStatus = { kind: SyncKind, enabled: boolean, };

export type TextureFile = { name: string, texture: string, };

export type Usage = { time: number, cpu: number, memory: number, };

export type UsageEvent = { id: string, usage: Usage, };

export type Vendor = "mojang" | "adoptium" | "zulu";

export type VersionFile = { name: string, url: string | null, size: number, };

export type VersionKind = "release" | "snapshot" | "old_beta" | "old_alpha" | "other";

export type Wardrobe = { skins: Array<Skin>, capes: Array<Cape>, };

export type World = { name: string, lastPlayed: string | null, icon: string | null, };
