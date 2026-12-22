import { client, type Unlisten } from '../core/transport';
import type {
  LaunchOptions,
  LogEvent,
  LogLine,
  QuickPlaySupport,
  RecentPlay,
  StatusEvent,
  Usage,
  UsageEvent,
} from '../generated/desktop';

export type {
  InstanceStatus,
  LaunchOptions,
  LaunchWarning,
  LogEvent,
  LogLevel,
  LogLine,
  QuickPlay,
  QuickPlaySupport,
  RecentPlay,
  StatusEvent,
  UsageEvent,
} from '../generated/desktop';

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
