export interface Routes {
  'GET /v1/servers': { params: Page; body: null; response: Paginated<Server> };
  'POST /v1/servers': { params: Record<symbol, never>; body: NewServer; response: Server };
  'PATCH /v1/servers/{server}': { params: { server: string, }; body: ServerUpdate; response: Server };
  'DELETE /v1/servers/{server}': { params: { server: string, }; body: null; response: null };
  'POST /v1/servers/{server}/install': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/start': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/stop': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/restart': { params: { server: string, }; body: null; response: Server };
  'POST /v1/servers/{server}/kill': { params: { server: string, }; body: null; response: Server };
  'GET /v1/servers/{server}/properties': { params: { server: string, }; body: null; response: Array<Property> };
  'PATCH /v1/servers/{server}/properties': { params: { server: string, }; body: { [key in string]: string | null }; response: Array<Property> };
  'GET /v1/server-software': { params: Record<symbol, never>; body: null; response: Array<Software> };
  'GET /v1/server-software/{software}/game-versions': { params: { software: string, }; body: null; response: Array<GameVersion> };
  'GET /v1/server-software/{software}/versions': { params: { software: string, gameVersion: string, }; body: null; response: Array<SoftwareVersion> };
  'GET /v1/servers/{server}/content': { params: { server: string, kind?: ContentKind | null, }; body: null; response: Array<ContentFile> };
  'GET /v1/servers/{server}/content/updates': { params: { server: string, kind?: ContentKind | null, }; body: null; response: Array<ContentUpdate> };
  'POST /v1/servers/{server}/content': { params: { server: string, }; body: ContentRequest; response: InstallReport };
  'PATCH /v1/servers/{server}/content/{file}': { params: { server: string, file: string, }; body: ContentToggle; response: ToggledContent };
  'DELETE /v1/servers/{server}/content/{file}': { params: { server: string, file: string, }; body: null; response: null };
  'GET /v1/content/curseforge-key': { params: Record<symbol, never>; body: null; response: KeyStatus };
  'GET /v1/disk-usage': { params: Record<symbol, never>; body: null; response: DiskUsage };
}

export type Capacity = { used: number, total: number, };

export type CommandSent = { next: number, };

export type ConsoleEvent = { "type": "logs" } & Logs | { "type": "sent" } & CommandSent | { "type": "rejected", error: ErrorPayload, } | { "type": "suggestions", id: number, start: number, values: Array<string>, };

export type ConsoleLink = { "type": "connected" } | { "type": "disconnected", error: ErrorPayload, };

export type ConsoleRequest = { "type": "command", command: string, } | { "type": "complete", id: number, text: string, };

export type ConsoleUpdate = ConsoleLink | ConsoleEvent;

export type ContentFile = { kind: ContentKind, fileName: string, name: string, enabled: boolean, size: number, source: ContentSource | null, };

export type ContentKind = "mod" | "plugin" | "resource_pack" | "shader_pack" | "data_pack" | "world" | "modpack";

export type ContentRequest = { provider: string, projectId: string, versionId?: string | null, kind?: ContentKind | null, };

export type ContentSource = { provider: string, projectId: string, versionId: string, title: string, version: string, iconUrl: string | null, url: string, };

export type ContentToggle = { enabled: boolean, };

export type ContentUpdate = { kind: ContentKind, fileName: string, provider: string, projectId: string, versionId: string, version: string, };

export type DiskUsage = { servers: Array<ServerDiskUsage>, gameFiles: number, java: number, cache: number, };

export type ErrorPayload = { code: string, params?: { [key in string]: string }, detail: string, };

export type GameVersion = { id: string, kind: GameVersionKind, released: string, };

export type GameVersionKind = "release" | "snapshot" | "old_beta" | "old_alpha" | "other";

export type ImportedContent = { kind: ContentKind, name: string, source: ContentSource | null, };

export type InstallPlannedEvent = { id: string, projectId: string, items: Array<PlannedContent>, };

export type InstallProgressEvent = { id: string, projectId: string, done: number, total: number, };

export type InstallReport = { installed: Array<string>, missing: Array<string>, };

export type KeyStatus = { builtIn: boolean, custom: boolean, };

export type LocalDaemonStatus = { "state": "not_installed" } | { "state": "stopped" } | { "state": "running", version: Version, };

export type LogLine = { position: number, source: LogSource, text: string, };

export type LogSource = "server" | "command" | "hestia";

export type Logs = { status: ServerStatus, lines: Array<LogLine>, next: number, };

export type MachineStats = { cpu: number, cores: number, memory: Capacity, disk: Capacity | null, };

export type NewServer = { name: string, software: string, softwareVersion?: string | null, gameVersion: string, ports?: { [key in string]: number }, memoryMax?: number | null, jvmArgs: Array<string>, eula: boolean, };

export type Page = { page: number, pageSize: number, };

export type PageInfo = { page: number, pageSize: number, totalItems: number, totalPages: number, };

export type Paginated<T> = { data: Array<T>, pagination: PageInfo, };

export type PlannedContent = { projectId: string, title: string, iconUrl: string | null, version: string, };

export type Property = { key: string, value: string, managed: boolean, };

export type Remote = { name: string, local: boolean, endpoint: string, } & ({ "state": "connecting" } | { "state": "connected", version: Version, } | { "state": "unreachable", error: ErrorPayload, });

export type RemoteLink = { "state": "connecting" } | { "state": "connected", version: Version, } | { "state": "unreachable", error: ErrorPayload, };

export type Server = { id: string, name: string, software: string, softwareVersion: string | null, gameVersion: string, ports: { [key in string]: number }, memoryMax: number, jvmArgs: Array<string>, createdAt: string, status: ServerStatus, };

export type ServerDiskUsage = { id: string, name: string, size: number, };

export type ServerStats = { id: string, name: string, usage: ServerUsage | null, };

export type ServerStatus = { "state": "stopped" } | { "state": "resolving" } | { "state": "java", done: number, total: number, } | { "state": "downloading", done: number, total: number, } | { "state": "processing" } | { "state": "starting" } | { "state": "running" } | { "state": "stopping" } | { "state": "failed", error: ErrorPayload, };

export type ServerUpdate = { name?: string | null, gameVersion?: string | null, softwareVersion?: string | null, ports?: { [key in string]: number }, memoryMax?: number | null, jvmArgs?: Array<string> | null, };

export type ServerUsage = { cpu: number, memory: number, memoryMax: number | null, blockRead: number, blockWritten: number, };

export type Software = { id: string, name: string, content: Array<ContentKind>, loaders: Array<string>, };

export type SoftwareVersion = { id: string, stable: boolean, };

export type Sourced<T> = { remote: string, } & T;

export type Stats = { time: string, machine: MachineStats, servers: Array<ServerStats>, };

export type StatusEvent = { id: string, } & ({ "state": "stopped" } | { "state": "resolving" } | { "state": "java", done: number, total: number, } | { "state": "downloading", done: number, total: number, } | { "state": "processing" } | { "state": "starting" } | { "state": "running" } | { "state": "stopping" } | { "state": "failed", error: ErrorPayload, });

export type ToggledContent = { fileName: string, };

export type Version = { version: string, apiVersion: string, os: string, arch: string, };
