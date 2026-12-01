// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { JavaRelease, JavaRuntime } from './types';
export type { JavaRelease, JavaRuntime } from './types';

uses(table, 'hestia:game');

export function installed(): Promise<Array<JavaRuntime>> {
  return invoke(table, 'hestia:game/java-read', 'installed', []) as Promise<Array<JavaRuntime>>;
}

export function releases(): Promise<Array<JavaRelease>> {
  return invoke(table, 'hestia:game/java-read', 'releases', []) as Promise<Array<JavaRelease>>;
}
