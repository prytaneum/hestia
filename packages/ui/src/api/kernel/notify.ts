// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';

uses(table, 'hestia:kernel');

export type Badge =
  | { tag: 'dot' }
  | { tag: 'count'; val: number };

export type Level = 'info' | 'warn' | 'error';

export function notify(level: Level, message: string): Promise<void> {
  return invoke(table, 'hestia:kernel/notify', 'notify', [level, message]) as Promise<void>;
}

export function confirm(message: string): Promise<boolean> {
  return invoke(table, 'hestia:kernel/notify', 'confirm', [message]) as Promise<boolean>;
}

export function openUrl(url: string): Promise<void> {
  return invoke(table, 'hestia:kernel/notify', 'open-url', [url]) as Promise<void>;
}

export function setBadge(page: string, badge: Badge | null): Promise<void> {
  return invoke(table, 'hestia:kernel/notify', 'set-badge', [page, badge]) as Promise<void>;
}
