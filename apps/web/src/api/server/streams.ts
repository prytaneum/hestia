import type { AppError } from '../core/error';
import { client } from '../core/transport';
import type { ServerRef, ServerStatus } from './server';

export interface ConsoleLine {
  position: number;
  source: 'server' | 'command' | 'hestia';
  text: string;
}

export type ConsoleUpdate =
  | { type: 'connected' }
  | { type: 'disconnected'; error: AppError }
  | { type: 'logs'; status: ServerStatus; lines: ConsoleLine[]; next: number }
  | { type: 'sent'; next: number }
  | { type: 'rejected'; error: AppError }
  | { type: 'suggestions'; id: number; start: number; values: string[] };

export type ConsoleRequest =
  | { type: 'command'; command: string }
  | { type: 'complete'; id: number; text: string };

export interface Capacity {
  used: number;
  total: number;
}

export interface MachineStats {
  cpu: number;
  cores: number;
  memory: Capacity;
  disk: Capacity | null;
}

export interface ServerUsage {
  cpu: number;
  memory: number;
  memoryMax: number | null;
  blockRead: number;
  blockWritten: number;
}

export interface Stats {
  time: string;
  machine: MachineStats;
  servers: { id: string; name: string; usage: ServerUsage | null }[];
}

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
