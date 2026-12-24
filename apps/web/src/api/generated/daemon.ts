export interface Routes {
  'GET /v1/servers': { params: Page; body: null; response: Paginated<Server> };
  'POST /v1/servers': { params: Record<symbol, never>; body: NewServer; response: Server };
  'POST /v1/servers/{server}/duplicate': { params: { server: string, }; body: ServerCopy; response: Server };
  'PATCH /v1/servers/{server}': { params: { server: string, }; body: ServerUpdate; response: Server };
  'DELETE /v1/servers/{server}': { params: { server: string, backups: boolean, }; body: null; response: null };
  'POST /v1/servers/{server}/install': { params: { server: string, }; body: null; response: Server };
  'GET /v1/servers/{server}/icon': { params: { server: string, }; body: null; response: string | null };
  'DELETE /v1/servers/{server}/icon': { params: { server: string, }; body: null; response: Server };
  'GET /v1/servers/{server}/java': { params: { server: string, }; body: null; response: JavaVersions | null };
  'GET /v1/servers/{server}/logs/files': { params: { server: string, }; body: null; response: Array<LogFile> };
  'GET /v1/servers/{server}/logs/files/content': { params: { server: string, path: string, }; body: null; response: LogText };
  'POST /v1/servers/{server}/start': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/stop': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/restart': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/kill': { params: { server: string, }; body: null; response: Server };
  'GET /v1/servers/{server}/properties': { params: { server: string, }; body: null; response: Array<Property> };
  'PATCH /v1/servers/{server}/properties': { params: { server: string, }; body: { [key in string]: string | null }; response: Array<Property> };
  'GET /v1/server-software': { params: Record<symbol, never>; body: null; response: Array<Software> };
  'GET /v1/server-software/{software}/game-versions': { params: { software: string, }; body: null; response: Array<GameVersion> };
  'GET /v1/server-software/{software}/versions': { params: { software: string, gameVersion: string, }; body: null; response: Array<SoftwareVersion> };
  'GET /v1/servers/{server}/software/update': { params: { server: string, }; body: null; response: SoftwareVersion | null };
  'GET /v1/servers/{server}/content': { params: { server: string, kind?: ContentKind | null, }; body: null; response: Array<ContentFile> };
  'GET /v1/servers/{server}/content/updates': { params: { server: string, kind?: ContentKind | null, }; body: null; response: Array<ContentUpdate> };
  'GET /v1/servers/{server}/content/compatibility': { params: { server: string, software?: string | null, gameVersion: string, }; body: null; response: Array<CheckedContent> };
  'POST /v1/servers/{server}/content': { params: { server: string, }; body: ContentRequest; response: InstallReport };
  'PATCH /v1/servers/{server}/content/{file}': { params: { server: string, file: string, }; body: ContentToggle; response: ToggledContent };
  'PUT /v1/servers/{server}/content/{file}/source': { params: { server: string, file: string, }; body: ContentTracking; response: null };
  'DELETE /v1/servers/{server}/content/{file}': { params: { server: string, file: string, }; body: null; response: null };
  'GET /v1/catalog/providers': { params: Record<symbol, never>; body: null; response: Array<ProviderInfo> };
  'POST /v1/catalog/search': { params: Record<symbol, never>; body: SearchQuery; response: Paginated<Project> };
  'GET /v1/catalog/providers/{provider}/categories': { params: { provider: string, kind: ContentKind, }; body: null; response: Array<Category> };
  'GET /v1/catalog/providers/{provider}/projects/{project}': { params: { provider: string, project: string, }; body: null; response: ProjectDetails };
  'POST /v1/catalog/versions': { params: Record<symbol, never>; body: VersionQuery; response: Array<ProjectVersion> };
  'POST /v1/catalog/providers/{provider}/key': { params: { provider: string, }; body: ProviderKey; response: KeyStatus };
  'DELETE /v1/catalog/providers/{provider}/key': { params: { provider: string, }; body: null; response: KeyStatus };
  'GET /v1/servers/{server}/pack': { params: { server: string, }; body: null; response: Pack | null };
  'GET /v1/servers/{server}/pack/update': { params: { server: string, }; body: null; response: PackUpdate | null };
  'POST /v1/servers/{server}/pack': { params: { server: string, clean: boolean, }; body: PackRequest; response: Server };
  'POST /v1/packs/server': { params: Record<symbol, never>; body: NewPackServer; response: Server };
  'DELETE /v1/servers/{server}/pack': { params: { server: string, }; body: null; response: null };
  'GET /v1/servers/{server}/worlds': { params: { server: string, }; body: null; response: Array<World> };
  'POST /v1/servers/{server}/worlds/{world}/use': { params: { server: string, world: string, }; body: null; response: null };
  'DELETE /v1/servers/{server}/worlds/{world}': { params: { server: string, world: string, }; body: null; response: null };
  'GET /v1/servers/{server}/players': { params: { server: string, }; body: null; response: Players };
  'GET /v1/servers/{server}/players/{player}': { params: { server: string, player: string, }; body: null; response: PlayerDetails };
  'POST /v1/servers/{server}/players/{player}': { params: { server: string, player: string, }; body: PlayerChange; response: null };
  'PATCH /v1/servers/{server}/whitelist': { params: { server: string, }; body: WhitelistUpdate; response: null };
  'GET /v1/servers/{server}/files': { params: { server: string, path: string, }; body: null; response: Array<FileEntry> };
  'POST /v1/servers/{server}/files': { params: { server: string, path: string, }; body: null; response: null };
  'PATCH /v1/servers/{server}/files': { params: { server: string, path: string, }; body: FileTarget; response: null };
  'DELETE /v1/servers/{server}/files': { params: { server: string, path: string, }; body: null; response: null };
  'GET /v1/servers/{server}/backups': { params: { server: string, }; body: null; response: Backups };
  'POST /v1/servers/{server}/backups': { params: { server: string, }; body: null; response: Backup };
  'GET /v1/backups': { params: Record<symbol, never>; body: null; response: Array<Backup> };
  'DELETE /v1/backups/{backup}': { params: { backup: string, }; body: null; response: null };
  'POST /v1/backups/{backup}/restore': { params: { backup: string, }; body: null; response: Server };
  'POST /v1/backups/{backup}/server': { params: { backup: string, }; body: NewServerName; response: Server };
  'GET /v1/servers/{server}/tasks': { params: { server: string, }; body: null; response: Array<Task> };
  'POST /v1/servers/{server}/tasks': { params: { server: string, }; body: NewTask; response: Task };
  'PATCH /v1/tasks/{task}': { params: { task: string, }; body: TaskUpdate; response: Task };
  'DELETE /v1/tasks/{task}': { params: { task: string, }; body: null; response: null };
  'POST /v1/tasks/{task}/run': { params: { task: string, }; body: null; response: null };
  'POST /v1/schedules/preview': { params: Record<symbol, never>; body: Schedule; response: Array<string> };
  'GET /v1/disk-usage': { params: Record<symbol, never>; body: null; response: DiskUsage };
}

export type Action = { "kind": "backup", keep: number, } | { "kind": "restart", warnMinutes: number, } | { "kind": "stop", warnMinutes: number, } | { "kind": "start" } | { "kind": "command", command: string, };

export type Backup = { id: string, kind: BackupKind, server: string, software: string, softwareVersion: string | null, gameVersion: string, contents: BackupContents, skipped: Array<string>, createdAt: string, } & ({ "state": "running" } | { "state": "finished", size: number, } | { "state": "failed", error: ErrorPayload, });

export type BackupContents = { worlds: number, content: number, other: number, };

export type BackupKind = "manual" | "automatic" | "beforeRestore";

export type Backups = { backups: Array<Backup>, available: number | null, };

export type Ban = { reason: string | null, source: string | null, expires: string | null, };

export type BlockedFile = { name: string, url: string, };

export type BodyFormat = "markdown" | "html";

export type Capacity = { used: number, total: number, };

export type Category = { id: string, name: string, group: string | null, };

export type Channel = "release" | "beta" | "alpha";

export type CheckedContent = { kind: ContentKind, fileName: string, name: string, } & ({ "state": "supported" } | { "state": "outdated", version: string, } | { "state": "unsupported" } | { "state": "unknown" });

export type CommandSent = { next: number, };

export type ConsoleEvent = { "type": "logs" } & Logs | { "type": "sent" } & CommandSent | { "type": "rejected", error: ErrorPayload, } | { "type": "suggestions", id: number, start: number, values: Array<string>, };

export type ConsoleLink = { "type": "connected" } | { "type": "disconnected", error: ErrorPayload, };

export type ConsoleRequest = { "type": "command", command: string, } | { "type": "complete", id: number, text: string, };

export type ConsoleUpdate = ConsoleLink | ConsoleEvent;

export type ContentFile = { kind: ContentKind, folder: string, fileName: string, name: string, enabled: boolean, size: number, source: ContentSource | null, sources: Array<ContentSource>, };

export type ContentKind = "mod" | "plugin" | "resource_pack" | "shader_pack" | "data_pack" | "world" | "modpack";

export type ContentRequest = { provider?: string | null, projectId: string, versionId?: string | null, kind?: ContentKind | null, };

export type ContentSource = { provider: string, projectId: string, versionId: string, title: string, version: string, iconUrl: string | null, url: string, };

export type ContentTarget = { gameVersion?: string, loaders?: Array<string>, };

export type ContentToggle = { enabled: boolean, };

export type ContentTracking = { provider: string, };

export type ContentUpdate = { kind: ContentKind, fileName: string, provider: string, projectId: string, versionId: string, version: string, };

export type CreateFromPackFile = { name: string, port?: number | null, memoryMax?: number | null, eula: boolean, };

export type DaemonBinary = { path: string, custom: boolean, missing: boolean, autostartAvailable: boolean, };

export type DiskUsage = { servers: Array<ServerDiskUsage>, gameFiles: number, java: number, cache: number, };

export type Environment = "client" | "server";

export type ErrorPayload = { code: string, params?: { [key in string]: string }, detail: string, };

export type FileEntry = { name: string, directory: boolean, size: number, modified: string | null, };

export type FileTarget = { to: string, };

export type FoundContent = { kind: ContentKind, count: number, };

export type FoundPort = { port: number, takenBy: string | null, };

export type FoundServer = { software: string | null, replaces: string | null, softwareVersion: string | null, gameVersion: string | null, port: FoundPort | null, worlds: Array<string>, content: Array<FoundContent>, };

export type GameVersion = { id: string, kind: GameVersionKind, released: string, };

export type GameVersionKind = "release" | "snapshot" | "old_beta" | "old_alpha" | "other";

export type IconDesign = { background: string, symbol: string, };

export type ImportServer = { name: string, software: string, softwareVersion?: string | null, gameVersion: string, port?: number | null, memoryMax?: number | null, eula: boolean, root: string, size: number, };

export type ImportedContent = { kind: ContentKind, name: string, source: ContentSource | null, };

export type InspectedServer = { path: string, root: string, name: string, size: number, found: FoundServer, };

export type InstallPlannedEvent = { id: string, projectId: string, items: Array<PlannedContent>, };

export type InstallProgressEvent = { id: string, projectId: string, done: number, total: number, };

export type InstallReport = { installed: Array<string>, missing: Array<string>, };

export type JavaVersions = { required: number, available: Array<number>, };

export type KeyStatus = { builtIn: boolean, custom: boolean, url: string, };

export type LocalDaemonStatus = { "state": "not_installed" } | { "state": "stopped" } | { "state": "running", version: Version, };

export type Location = { dimension: string, x: number, y: number, z: number, };

export type LogFile = { path: string, kind: LogKind, at: string, size: number, cause: string | null, };

export type LogKind = "log" | "crash";

export type LogLevel = "info" | "warn" | "error";

export type LogLine = { position: number, source: LogSource, text: string, mark: LogMark | null, };

export type LogMark = { level: LogLevel, lead: number, };

export type LogSource = "server" | "command" | "hestia";

export type LogText = { lines: Array<MarkedLine>, truncated: boolean, };

export type Logs = { status: ServerStatus, lines: Array<LogLine>, next: number, };

export type MachineStats = { cpu: number, cores: number, memory: Capacity, disk: Capacity | null, };

export type MarkedLine = { text: string, mark: LogMark | null, };

export type NewPackServer = { pack: PackRequest, name: string, port?: number | null, memoryMax?: number | null, eula: boolean, };

export type NewServer = { name: string, software: string, softwareVersion?: string | null, gameVersion: string, ports?: { [key in string]: number }, memoryMax?: number | null, jvmArgs: Array<string>, eula: boolean, };

export type NewServerName = { name: string, };

export type NewTask = { action: Action, schedule: Schedule, };

export type Pack = { name: string, version: string, link: PackLink | null, blocked: Array<BlockedFile>, files: Array<string>, };

export type PackInfo = { name: string, version: string, gameVersion: string, loader: string, };

export type PackLink = { provider: string, projectId: string, versionId: string, iconUrl: string | null, url: string, };

export type PackRequest = { provider?: string | null, projectId: string, versionId?: string | null, };

export type PackUpdate = { versionId: string, version: string, loaders: Array<string>, gameVersions: Array<string>, serverPackSize: number | null, };

export type Page = { page: number, pageSize: number, };

export type PageInfo = { page: number, pageSize: number, totalItems: number, totalPages: number, };

export type Paginated<T> = { data: Array<T>, pagination: PageInfo, };

export type PlannedContent = { projectId: string, title: string, iconUrl: string | null, version: string, };

export type Player = { uuid: string | null, name: string, onlineSince: string | null, lastSeen: string | null, operator: boolean, whitelisted: boolean, ban: Ban | null, };

export type PlayerChange = { "action": "op" } | { "action": "deop" } | { "action": "allow" } | { "action": "disallow" } | { "action": "ban", reason: string | null, } | { "action": "pardon" } | { "action": "kick", reason: string | null, };

export type PlayerDetails = { playSeconds: number | null, deaths: number | null, location: Location | null, };

export type Players = { tracked: boolean, whitelist: boolean, max: number, players: Array<Player>, };

export type Project = { provider: string, kind: ContentKind, id: string, reference: string, title: string, summary: string, author: string | null, iconUrl: string | null, downloads: number, url: string, };

export type ProjectDetails = { body: string, format: BodyFormat, sourceUrl: string | null, issuesUrl: string | null, wikiUrl: string | null, discordUrl: string | null, categories: Array<string>, followers: number | null, updated: string | null, license: string | null, };

export type ProjectVersion = { provider: string, projectId: string, id: string, number: string, channel: Channel, published: string, gameVersions: Array<string>, loaders: Array<string>, file: VersionFile, serverPack: VersionFile | null, };

export type Property = { key: string, value: string, managed: boolean, };

export type ProviderInfo = { id: string, name: string, kinds: Array<ContentKind>, sorts: Array<Sort>, environment: boolean, key: KeyStatus | null, };

export type ProviderKey = { key: string, };

export type Remote = { name: string, local: boolean, sharesHome: boolean, endpoint: string, } & ({ "state": "connecting" } | { "state": "connected", version: Version, } | { "state": "unreachable", error: ErrorPayload, });

export type RemoteLink = { "state": "connecting" } | { "state": "connected", version: Version, } | { "state": "unreachable", error: ErrorPayload, };

export type Schedule = { "kind": "weekly", days: Array<'Mon' | 'Tue' | 'Wed' | 'Thu' | 'Fri' | 'Sat' | 'Sun'>, time: string, zone: string, } | { "kind": "interval", minutes: number, } | { "kind": "cron", expression: string, zone: string, };

export type SearchQuery = { provider: string, kinds: Array<ContentKind>, text: string, target: ContentTarget, sort: Sort, categories: Array<Array<string>>, environment: Environment | null, page: Page, };

export type Server = { id: string, name: string, software: string, softwareVersion: string | null, gameVersion: string, ports: { [key in string]: number }, memoryMax: number, jvmArgs: Array<string>, java: number | null, restartOnCrash: boolean, icon: ServerIcon | null, createdAt: string, status: ServerStatus, };

export type ServerChangedEvent = { id: string, };

export type ServerCopy = { name: string, tasks: boolean, };

export type ServerDiskUsage = { id: string, name: string, size: number, };

export type ServerIcon = { "kind": "generated" } & IconDesign | { "kind": "image", key: string, };

export type ServerStats = { id: string, name: string, usage: ServerUsage | null, };

export type ServerStatus = { "state": "stopped" } | { "state": "resolving" } | { "state": "copying", done: number, total: number, } | { "state": "java", done: number, total: number, } | { "state": "downloading", done: number, total: number, } | { "state": "processing" } | { "state": "starting" } | { "state": "running" } | { "state": "stopping" } | { "state": "failed", error: ErrorPayload, };

export type ServerUpdate = { name?: string | null, software?: string | null, gameVersion?: string | null, softwareVersion?: string | null, ports?: { [key in string]: number }, memoryMax?: number | null, jvmArgs?: Array<string> | null, java?: number | null | null, restartOnCrash?: boolean | null, };

export type ServerUsage = { cpu: number, memory: number, memoryMax: number | null, blockRead: number, blockWritten: number, };

export type Software = { id: string, name: string, content: Array<ContentKind>, loaders: Array<string>, rootFile: string, evidence: Array<string>, };

export type SoftwareVersion = { id: string, stable: boolean, };

export type Sort = "relevance" | "downloads" | "follows" | "newest" | "updated";

export type Sourced<T> = { remote: string, } & T;

export type Stats = { time: string, machine: MachineStats, servers: Array<ServerStats>, };

export type StatusEvent = { id: string, } & ({ "state": "stopped" } | { "state": "resolving" } | { "state": "copying", done: number, total: number, } | { "state": "java", done: number, total: number, } | { "state": "downloading", done: number, total: number, } | { "state": "processing" } | { "state": "starting" } | { "state": "running" } | { "state": "stopping" } | { "state": "failed", error: ErrorPayload, });

export type Task = { id: string, action: Action, schedule: Schedule, enabled: boolean, running: boolean, next: string | null, last: TaskRun | null, };

export type TaskRun = { at: string, error: ErrorPayload | null, };

export type TaskUpdate = { action?: Action | null, schedule?: Schedule | null, enabled?: boolean | null, };

export type ToggledContent = { fileName: string, };

export type Version = { version: string, apiVersion: string, os: string, arch: string, executable?: string | null, };

export type VersionFile = { name: string, url: string | null, size: number, };

export type VersionQuery = { provider: string, projectId: string, kind: ContentKind, target: ContentTarget, };

export type WhitelistUpdate = { enabled: boolean, };

export type World = { name: string, active: boolean, lastPlayed: string | null, };
