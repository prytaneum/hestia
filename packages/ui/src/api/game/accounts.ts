// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { Account } from './types';
export type { Account } from './types';

uses(table, 'hestia:game');

export function signedIn(): Promise<Array<Account>> {
  return invoke(table, 'hestia:game/accounts', 'signed-in', []) as Promise<Array<Account>>;
}
