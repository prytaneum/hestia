// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Process } from './types';
export type { Process } from './types';

uses(table, 'hestia:game');

export function tracked(): Promise<Array<Process>> {
  return invoke(table, 'hestia:game/processes', 'tracked', []) as Promise<Array<Process>>;
}
