// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export interface Ready {
  server: string;
}

export function onServerReady(handler: (event: Ready) => void): () => void {
  return subscribe(table, 'hestia:servers/on-server-ready', handler);
}
