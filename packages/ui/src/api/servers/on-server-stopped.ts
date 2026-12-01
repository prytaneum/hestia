// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { subscribe, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export interface Stopped {
  server: string;
  success: boolean;
  exitCode: number | null;
}

export function onServerStopped(handler: (event: Stopped) => void): () => void {
  return subscribe(table, 'hestia:servers/on-server-stopped', handler);
}
