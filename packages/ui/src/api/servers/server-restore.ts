// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Backup } from './types';
export type { Backup } from './types';

uses(table, 'hestia:servers');

export function restore(server: string, backup: string): Promise<Backup> {
  return invoke(table, 'hestia:servers/server-restore', 'restore', [server, backup]) as Promise<Backup>;
}

export function remove(server: string, backup: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-restore', 'remove', [server, backup]) as Promise<void>;
}
