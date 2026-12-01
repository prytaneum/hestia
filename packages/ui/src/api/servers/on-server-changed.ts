// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export interface Changed {
  server: string;
}

export function onServerChanged(handler: (event: Changed) => void): () => void {
  return subscribe(table, 'hestia:servers/on-server-changed', handler);
}
