// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:kernel');

export function get(key: string): Promise<string | null> {
  return invoke(table, 'hestia:kernel/settings', 'get', [key]) as Promise<string | null>;
}

export function set(key: string, value: string): Promise<void> {
  return invoke(table, 'hestia:kernel/settings', 'set', [key, value]) as Promise<void>;
}
