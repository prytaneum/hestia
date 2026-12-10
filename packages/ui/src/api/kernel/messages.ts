// Generated from the WIT by cargo xtask wire. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:kernel');

export function text(key: string, args: Array<[string, string]>): Promise<string> {
  return invoke(table, 'hestia:kernel/messages', 'text', [key, args]) as Promise<string>;
}
