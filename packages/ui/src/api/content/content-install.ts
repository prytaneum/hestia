// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { AddItem, ContentKind, Entry, EntryKind, Installed } from './types';
export type { AddItem, ContentKind, Entry, EntryKind, Installed } from './types';

uses(table, 'hestia:content');

export interface PackInstalled {
  entry: string;
  entryName: string;
}

export interface PackRef {
  source: string;
  project: string;
  version: string;
  url: string;
}

export type PackTarget =
  | { tag: 'create'; val: string }
  | { tag: 'existing'; val: string };

export function add(entry: Entry, kind: ContentKind, source: string, items: Array<AddItem>): Promise<Installed> {
  return invoke(table, 'hestia:content/content-install', 'add', [entry, kind, source, items]) as Promise<Installed>;
}

export function remove(entry: Entry, kind: ContentKind, items: Array<string>): Promise<void> {
  return invoke(table, 'hestia:content/content-install', 'remove', [entry, kind, items]) as Promise<void>;
}

export function enable(entry: Entry, kind: ContentKind, item: string, enabled: boolean): Promise<void> {
  return invoke(table, 'hestia:content/content-install', 'enable', [entry, kind, item, enabled]) as Promise<void>;
}

export function hold(entry: Entry, kind: ContentKind, item: string, held: boolean): Promise<void> {
  return invoke(table, 'hestia:content/content-install', 'hold', [entry, kind, item, held]) as Promise<void>;
}

export function setVersion(entry: Entry, kind: ContentKind, item: string, version: string): Promise<Installed> {
  return invoke(table, 'hestia:content/content-install', 'set-version', [entry, kind, item, version]) as Promise<Installed>;
}

export function update(entry: Entry, kind: ContentKind, items: Array<string>): Promise<Installed> {
  return invoke(table, 'hestia:content/content-install', 'update', [entry, kind, items]) as Promise<Installed>;
}

export function installPack(side: EntryKind, pack: PackRef, target: PackTarget, eula: boolean): Promise<PackInstalled> {
  return invoke(table, 'hestia:content/content-install', 'install-pack', [side, pack, target, eula]) as Promise<PackInstalled>;
}

export function updatePack(entry: Entry, version: string, allowDowngrade: boolean): Promise<PackInstalled> {
  return invoke(table, 'hestia:content/content-install', 'update-pack', [entry, version, allowDowngrade]) as Promise<PackInstalled>;
}
