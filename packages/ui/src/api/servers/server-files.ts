// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export function write(server: string, path: string, content: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-files', 'write', [server, path, content]) as Promise<void>;
}

export function makeDirectory(server: string, path: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-files', 'make-directory', [server, path]) as Promise<void>;
}

export function move(server: string, source: string, destination: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-files', 'move', [server, source, destination]) as Promise<void>;
}

export function copy(server: string, source: string, destination: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-files', 'copy', [server, source, destination]) as Promise<void>;
}

export function remove(server: string, paths: Array<string>): Promise<void> {
  return invoke(table, 'hestia:servers/server-files', 'remove', [server, paths]) as Promise<void>;
}

export function extract(server: string, source: string, destination: string): Promise<void> {
  return invoke(table, 'hestia:servers/server-files', 'extract', [server, source, destination]) as Promise<void>;
}
