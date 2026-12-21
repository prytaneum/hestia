import type { AppError } from '../core/error';
import { client, type Unlisten } from '../core/transport';
import type { Usage } from '../core/usage';
import type { SyncKind } from './sync';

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
  | { state: 'copying'; done: number; total: number }
  | { state: 'exporting'; done: number; total: number }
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

const STATUS_EVENT = 'instance:status';
const LOG_EVENT = 'instance:log';
const USAGE_EVENT = 'instance:usage';

export const sessionApi = {
  launch: (id: string, options?: LaunchOptions) =>
    client.call<void>('instance', 'launch', { id, options }),
  stop: (id: string) => client.call<void>('instance', 'stop', { id }),
  status: () => client.call<StatusEvent[]>('instance', 'status'),
  dismiss: (id: string) => client.call<void>('instance', 'dismiss', { id }),
  quickPlaySupport: (id: string) =>
    client.call<QuickPlaySupport>('instance', 'quick_play_support', { id }),
  recentPlays: (limit: number, id?: string, perInstance = false) =>
    client.call<RecentPlay[]>('instance', 'recent_plays', {
      id: id ?? null,
      limit,
      perInstance,
    }),
  logs: (id: string) => client.call<LogLine[]>('instance', 'logs', { id }),
  usage: (id: string) => client.call<Usage[]>('instance', 'usage', { id }),
  onStatus: (handler: (event: StatusEvent) => void): Promise<Unlisten> =>
    client.listen<StatusEvent>(STATUS_EVENT, handler),
  onLog: (handler: (event: LogEvent) => void): Promise<Unlisten> =>
    client.listen<LogEvent>(LOG_EVENT, handler),
  onUsage: (handler: (event: UsageEvent) => void): Promise<Unlisten> =>
    client.listen<UsageEvent>(USAGE_EVENT, handler),
};
