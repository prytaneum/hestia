// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Instance } from './types';
export type { Instance } from './types';

uses(table, 'hestia:instances');

export function create(name: string, flavor: string, version: string, loaderVersion: string | null): Promise<Instance> {
  return invoke(table, 'hestia:instances/instance-manage', 'create', [name, flavor, version, loaderVersion]) as Promise<Instance>;
}

export function rename(instance: string, name: string): Promise<string> {
  return invoke(table, 'hestia:instances/instance-manage', 'rename', [instance, name]) as Promise<string>;
}

export function remove(instance: string): Promise<void> {
  return invoke(table, 'hestia:instances/instance-manage', 'remove', [instance]) as Promise<void>;
}

export function configGet(instance: string, key: string): Promise<string> {
  return invoke(table, 'hestia:instances/instance-manage', 'config-get', [instance, key]) as Promise<string>;
}

export function configSet(instance: string, key: string, value: string): Promise<void> {
  return invoke(table, 'hestia:instances/instance-manage', 'config-set', [instance, key, value]) as Promise<void>;
}

export function update(instance: string, version: string, loaderVersion: string | null, allowDowngrade: boolean): Promise<Instance> {
  return invoke(table, 'hestia:instances/instance-manage', 'update', [instance, version, loaderVersion, allowDowngrade]) as Promise<Instance>;
}
