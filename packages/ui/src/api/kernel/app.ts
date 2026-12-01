// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:kernel');

export interface AppInfo {
  name: string;
  version: string;
  channel: string;
  os: string;
  arch: string;
  online: boolean;
}

export function info(): Promise<AppInfo> {
  return invoke(table, 'hestia:kernel/app', 'info', []) as Promise<AppInfo>;
}
