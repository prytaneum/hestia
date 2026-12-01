// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export function start(server: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-control', 'start', [server]) as Promise<void>;
}

export function stop(server: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-control', 'stop', [server]) as Promise<void>;
}

export function restart(server: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-control', 'restart', [server]) as Promise<void>;
}
