// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export interface Started {
  server: string;
}

export function onServerStarted(handler: (event: Started) => void): () => void {
  return subscribe(table, 'hestia:servers/on-server-started', handler);
}
