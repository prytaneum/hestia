// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Edition, Flavor, GameVersion, Side } from './types';
export type { Edition, Flavor, GameVersion, Side } from './types';

uses(table, 'hestia:game');

export function offered(side: Side, edition: Edition): Promise<Array<Flavor>> {
  return invoke(table, 'hestia:game/flavors', 'offered', [side, edition]) as Promise<Array<Flavor>>;
}

export function versions(side: Side, edition: Edition, flavor: string): Promise<Array<GameVersion>> {
  return invoke(table, 'hestia:game/flavors', 'versions', [side, edition, flavor]) as Promise<Array<GameVersion>>;
}

export function loaders(side: Side, edition: Edition, flavor: string, version: string): Promise<Array<string>> {
  return invoke(table, 'hestia:game/flavors', 'loaders', [side, edition, flavor, version]) as Promise<Array<string>>;
}
