// Generated from the WIT by cargo xtask wire. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Session } from './types';
export type { Session } from './types';

uses(table, 'hestia:instances');

export function launch(instance: string, account: string | null, newSession: boolean): Promise<Session> {
  return invoke(table, 'hestia:instances/instance-launch', 'launch', [instance, account, newSession]) as Promise<Session>;
}

export function stop(instance: string, session: string | null): Promise<void> {
  return invoke(table, 'hestia:instances/instance-launch', 'stop', [instance, session]) as Promise<void>;
}
