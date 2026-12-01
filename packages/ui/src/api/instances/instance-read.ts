// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Instance, Screenshot, ServerEntry, WorldInfo } from './types';
export type { Instance, Screenshot, ServerEntry, WorldInfo } from './types';

uses(table, 'hestia:instances');

export function list(): Promise<Array<Instance>> {
  return invoke(table, 'hestia:instances/instance-read', 'list', []) as Promise<Array<Instance>>;
}

export function info(instance: string): Promise<Instance> {
  return invoke(table, 'hestia:instances/instance-read', 'info', [instance]) as Promise<Instance>;
}

export function worlds(instance: string): Promise<Array<WorldInfo>> {
  return invoke(table, 'hestia:instances/instance-read', 'worlds', [instance]) as Promise<Array<WorldInfo>>;
}

export function servers(instance: string): Promise<Array<ServerEntry>> {
  return invoke(table, 'hestia:instances/instance-read', 'servers', [instance]) as Promise<Array<ServerEntry>>;
}

export function screenshots(instance: string): Promise<Array<Screenshot>> {
  return invoke(table, 'hestia:instances/instance-read', 'screenshots', [instance]) as Promise<Array<Screenshot>>;
}
