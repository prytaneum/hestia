import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import { client } from './client';
import type { InstallRequest, ProviderId, Version } from './content';
import type { AppError } from './error';
import type { Usage } from './usage';

export const LOADER_KINDS = [
  'vanilla',
  'fabric',
  'quilt',
  'forge',
  'neoforge',
] as const;

export type LoaderKind = (typeof LOADER_KINDS)[number];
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
}

export interface NewInstance {
  name: string;
  gameVersion: string;
  loader: LoaderKind;
  loaderVersion: string | null;
}

export interface InstanceUpdate extends NewInstance {
  javaRuntime: string | null;
  memoryMax: number | null;
  jvmArgs: string[] | null;
  resolution: Resolution | null;
}

export interface LaunchOptions {
  account?: string;
}

export type LaunchWarning = {
  kind: 'java_mismatch';
  expected: number;
  found: number;
};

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
  loaders: () => client.call<LoaderKind[]>('plugin:instance|loaders'),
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
  remove: (id: string) => client.call<void>('plugin:instance|remove', { id }),
  install: (id: string) =>
    client.call<void>('plugin:instance|install_instance', { id }),
  repair: (id: string) => client.call<void>('plugin:instance|repair', { id }),
  launch: (id: string, options?: LaunchOptions) =>
    client.call<void>('plugin:instance|launch', { id, options }),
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
  onStatus: (handler: (event: StatusEvent) => void): Promise<UnlistenFn> =>
    listen<StatusEvent>(STATUS_EVENT, (event) => handler(event.payload)),
  onLog: (handler: (event: LogEvent) => void): Promise<UnlistenFn> =>
    listen<LogEvent>(LOG_EVENT, (event) => handler(event.payload)),
  onUsage: (handler: (event: UsageEvent) => void): Promise<UnlistenFn> =>
    listen<UsageEvent>(USAGE_EVENT, (event) => handler(event.payload)),
};
