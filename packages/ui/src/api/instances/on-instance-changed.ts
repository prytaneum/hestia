// Generated from the WIT by cargo xtask wire. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:instances');

export interface Changed {
  instance: string;
}

export function onInstanceChanged(handler: (event: Changed) => void): () => void {
  return subscribe(table, 'hestia:instances/on-instance-changed', handler);
}
