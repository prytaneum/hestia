// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:instances');

export interface Launched {
  instance: string;
  session: string;
}

export function onInstanceLaunched(handler: (event: Launched) => void): () => void {
  return subscribe(table, 'hestia:instances/on-instance-launched', handler);
}
