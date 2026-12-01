// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Backup } from './types';
export type { Backup } from './types';

uses(table, 'hestia:servers');

export function create(server: string): Promise<Backup> {
  return invoke(table, 'hestia:servers/server-backup', 'create', [server]) as Promise<Backup>;
}
