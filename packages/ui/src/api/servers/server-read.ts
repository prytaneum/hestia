// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Backup, PingReply, Server, ServerDetails, Task, WorldInfo } from './types';
export type { Backup, PingReply, Server, ServerDetails, Task, WorldInfo } from './types';

uses(table, 'hestia:servers');

export function list(): Promise<Array<Server>> {
  return invoke(table, 'hestia:servers/server-read', 'list', []) as Promise<Array<Server>>;
}

export function details(server: string): Promise<ServerDetails> {
  return invoke(table, 'hestia:servers/server-read', 'details', [server]) as Promise<ServerDetails>;
}

export function status(server: string): Promise<Server> {
  return invoke(table, 'hestia:servers/server-read', 'status', [server]) as Promise<Server>;
}

export function ping(server: string): Promise<PingReply> {
  return invoke(table, 'hestia:servers/server-read', 'ping', [server]) as Promise<PingReply>;
}

export function worlds(server: string): Promise<Array<WorldInfo>> {
  return invoke(table, 'hestia:servers/server-read', 'worlds', [server]) as Promise<Array<WorldInfo>>;
}

export function backups(server: string): Promise<Array<Backup>> {
  return invoke(table, 'hestia:servers/server-read', 'backups', [server]) as Promise<Array<Backup>>;
}

export function tasks(server: string): Promise<Array<Task>> {
  return invoke(table, 'hestia:servers/server-read', 'tasks', [server]) as Promise<Array<Task>>;
}
