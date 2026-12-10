// Generated from the WIT by cargo xtask wire. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:instances');

export interface Exited {
  instance: string;
  session: string;
  playedSeconds: bigint;
}

export function onInstanceExited(handler: (event: Exited) => void): () => void {
  return subscribe(table, 'hestia:instances/on-instance-exited', handler);
}
