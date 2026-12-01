// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:kernel');

export interface EntryScope {
  all: boolean;
  ids: Array<string>;
}

export function granted(permission: string): Promise<boolean> {
  return invoke(table, 'hestia:kernel/permissions', 'granted', [permission]) as Promise<boolean>;
}

export function entries(): Promise<EntryScope> {
  return invoke(table, 'hestia:kernel/permissions', 'entries', []) as Promise<EntryScope>;
}
