// Generated from the WIT by cargo xtask wire. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:servers');

export function command(server: string, command: string): Promise<string> {
  return invoke(table, 'hestia:servers/server-console', 'command', [server, command]) as Promise<string>;
}
