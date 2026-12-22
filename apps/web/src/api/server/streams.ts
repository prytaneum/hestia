import { client } from '../core/transport';
import type { ConsoleRequest, ConsoleUpdate, Stats } from '../generated/daemon';
import type { ServerRef } from './server';

export type {
  Capacity,
  ConsoleRequest,
  ConsoleUpdate,
  LogLine as ConsoleLine,
  MachineStats,
  ServerUsage,
  Stats,
} from '../generated/daemon';

export const serverStreamApi = {
  openConsole: (
    { remote, id }: ServerRef,
    handler: (update: ConsoleUpdate) => void,
  ) =>
    client.call<number>('server', 'open_console', {
      remote,
      server: id,
      onUpdate: client.stream(handler),
    }),
  sendConsole: (stream: number, request: ConsoleRequest) =>
    client.call<void>('server', 'send_console', { id: stream, request }),
  watchStats: (remote: string, handler: (stats: Stats) => void) =>
    client.call<number>('server', 'watch_stats', {
      remote,
      onStats: client.stream(handler),
    }),
  close: (stream: number) =>
    client.call<void>('server', 'close_stream', { id: stream }),
};
