// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Task } from './types';
export type { Task } from './types';

uses(table, 'hestia:servers');

export function save(server: string, task: Task): Promise<Task> {
  return invoke(table, 'hestia:servers/server-tasks', 'save', [server, task]) as Promise<Task>;
}

export function remove(server: string, id: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-tasks', 'remove', [server, id]) as Promise<void>;
}
