import { client, type Unlisten } from './client';
import type { InstallRequest, ProviderId, Version } from './content';
import type { AppError } from './error';
import type { SyncKind } from './sync';
import type { Usage } from './usage';

export type LoaderKind = string;

export interface LoaderInfo {
  id: LoaderKind;
  name: string;
  hasVersions: boolean;
}

export type VersionKind =
  | 'release'
  | 'snapshot'
  | 'old_beta'
  | 'old_alpha'
  | 'other';

export interface GameVersion {
  id: string;
  kind: VersionKind;
  released: string;
}

export interface LoaderVersion {
  id: string;
  stable: boolean;
}

export interface Resolution {
  width: number;
  height: number;
}

export interface GeneratedIcon {
  kind: 'generated';
  background: string;
  symbol: string;
}

export type InstanceIcon = GeneratedIcon | { kind: 'image'; key: string };

export type IconChoice = GeneratedIcon | { kind: 'image'; png: string };

export interface Instance {
  id: string;
  name: string;
  gameVersion: string;
  loader: LoaderKind;
  loaderVersion: string | null;
  javaRuntime: string | null;
  memoryMax: number | null;
  jvmArgs: string[] | null;
  resolution: Resolution | null;
  createdAt: string;
  lastPlayedAt: string | null;
  icon: InstanceIcon | null;
}

export interface NewInstance {
  name: string;
  gameVersion: string;
  loader: LoaderKind;
  loaderVersion: string | null;
  icon: IconChoice | null;
}

export interface InstanceUpdate extends Omit<NewInstance, 'icon'> {
  javaRuntime: string | null;
  memoryMax: number | null;
  jvmArgs: string[] | null;
  resolution: Resolution | null;
}

export type QuickPlay =
  | { kind: 'world'; name: string }
  | { kind: 'server'; address: string };

export interface QuickPlaySupport {
  world: boolean;
  server: boolean;
}

export interface RecentPlay {
  instanceId: string;
  target: QuickPlay;
  name: string;
  icon: string | null;
  lastPlayed: string;
}

export interface LaunchOptions {
  account?: string;
  quickPlay?: QuickPlay;
}

export type LaunchWarning =
  | { kind: 'java_mismatch'; expected: number; found: number }
  | { kind: 'sync_skipped'; sync: SyncKind };

export type InstanceStatus =
  | { state: 'idle' }
  | { state: 'resolving' }
  | { state: 'java'; done: number; total: number }
  | { state: 'downloading'; done: number; total: number }
  | { state: 'processing'; done: number; total: number }
  | { state: 'starting' }
  | {
      state: 'running';
      pid: number | null;
      offline: boolean;
      memoryMax: number | null;
      warnings: LaunchWarning[];
    }
  | { state: 'exited'; code: number | null }
  | { state: 'failed'; error: AppError };

export type StatusEvent = { id: string } & InstanceStatus;

export type LogLevel = 'trace' | 'debug' | 'info' | 'warn' | 'error' | 'fatal';

export interface LogLine {
  stream: 'stdout' | 'stderr';
  level: LogLevel | null;
  time: number | null;
  thread: string | null;
  message: string;
}

export interface LogEvent {
  id: string;
  lines: LogLine[];
}

export interface UsageEvent {
  id: string;
  usage: Usage;
}

export interface Blocked {
  name: string;
  url: string;
}

export interface Modpack {
  name: string;
  version: string;
  provider: ProviderId | null;
  projectId: string | null;
  versionId: string | null;
  iconUrl: string | null;
  url: string | null;
  blocked: Blocked[];
}

const STATUS_EVENT = 'instance:status';
const LOG_EVENT = 'instance:log';
const USAGE_EVENT = 'instance:usage';

export const instanceApi = {
  gameVersions: (loader: LoaderKind) =>
    client.call<GameVersion[]>('plugin:instance|game_versions', { loader }),
  loaders: () => client.call<LoaderInfo[]>('plugin:instance|loaders'),
  loaderVersions: (loader: LoaderKind, game: string) =>
    client.call<LoaderVersion[]>('plugin:instance|loader_versions', {
      loader,
      game,
    }),
  list: () => client.call<Instance[]>('plugin:instance|list'),
  get: (id: string) => client.call<Instance>('plugin:instance|get', { id }),
  create: (instance: NewInstance) =>
    client.call<Instance>('plugin:instance|create', { instance }),
  update: (id: string, update: InstanceUpdate) =>
    client.call<Instance>('plugin:instance|update_instance', { id, update }),
  setIcon: (id: string, icon: IconChoice | null) =>
    client.call<Instance>('plugin:instance|set_icon', { id, icon }),
  readIcon: (path: string) =>
    client.call<string>('plugin:instance|read_icon', { path }),
  iconImage: (id: string) =>
    client.call<string | null>('plugin:instance|icon_image', { id }),
  remove: (id: string) => client.call<void>('plugin:instance|remove', { id }),
  install: (id: string) =>
    client.call<void>('plugin:instance|install_instance', { id }),
  repair: (id: string) => client.call<void>('plugin:instance|repair', { id }),
  launch: (id: string, options?: LaunchOptions) =>
    client.call<void>('plugin:instance|launch', { id, options }),
  quickPlaySupport: (id: string) =>
    client.call<QuickPlaySupport>('plugin:instance|quick_play_support', { id }),
  recentPlays: (limit: number, id?: string) =>
    client.call<RecentPlay[]>('plugin:instance|recent_plays', {
      id: id ?? null,
      limit,
    }),
  stop: (id: string) => client.call<void>('plugin:instance|stop', { id }),
  status: () => client.call<StatusEvent[]>('plugin:instance|status'),
  dismiss: (id: string) => client.call<void>('plugin:instance|dismiss', { id }),
  logs: (id: string) => client.call<LogLine[]>('plugin:instance|logs', { id }),
  usage: (id: string) => client.call<Usage[]>('plugin:instance|usage', { id }),
  openFolder: (id: string) =>
    client.call<void>('plugin:instance|open_folder', { id }),
  installPack: (request: InstallRequest) =>
    client.call<Instance>('plugin:instance|install_pack', { request }),
  importPack: (path: string) =>
    client.call<Instance>('plugin:instance|import_pack', { path }),
  pack: (id: string) =>
    client.call<Modpack | null>('plugin:instance|pack', { id }),
  packUpdate: (id: string) =>
    client.call<Version | null>('plugin:instance|pack_update', { id }),
  updatePack: (id: string, versionId: string) =>
    client.call<void>('plugin:instance|update_pack', { id, versionId }),
  onStatus: (handler: (event: StatusEvent) => void): Promise<Unlisten> =>
    client.listen<StatusEvent>(STATUS_EVENT, handler),
  onLog: (handler: (event: LogEvent) => void): Promise<Unlisten> =>
    client.listen<LogEvent>(LOG_EVENT, handler),
  onUsage: (handler: (event: UsageEvent) => void): Promise<Unlisten> =>
    client.listen<UsageEvent>(USAGE_EVENT, handler),
};
