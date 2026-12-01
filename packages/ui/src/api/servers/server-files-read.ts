// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { FileEntry } from './types';
export type { FileEntry } from './types';

uses(table, 'hestia:servers');

export function list(server: string, path: string): Promise<Array<FileEntry>> {
  return invoke(table, 'hestia:servers/server-files-read', 'list', [server, path]) as Promise<Array<FileEntry>>;
}

export function read(server: string, path: string): Promise<string> {
  return invoke(table, 'hestia:servers/server-files-read', 'read', [server, path]) as Promise<string>;
}
