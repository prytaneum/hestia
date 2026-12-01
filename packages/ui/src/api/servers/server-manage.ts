// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { NewServer, Server } from './types';
export type { NewServer, Server } from './types';

uses(table, 'hestia:servers');

export function create(spec: NewServer): Promise<Server> {
  return invoke(table, 'hestia:servers/server-manage', 'create', [spec]) as Promise<Server>;
}

export function changeVersion(server: string, version: string, loaderVersion: string | null, allowDowngrade: boolean, restart: boolean): Promise<Server> {
  return invoke(table, 'hestia:servers/server-manage', 'change-version', [server, version, loaderVersion, allowDowngrade, restart]) as Promise<Server>;
}

export function rename(server: string, name: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-manage', 'rename', [server, name]) as Promise<void>;
}

export function remove(server: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-manage', 'remove', [server]) as Promise<void>;
}

export function setConfig(server: string, key: string, value: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-manage', 'set-config', [server, key, value]) as Promise<void>;
}
