// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke, uses } from '#/wire/client';
import { table } from '../table';
import type { JavaRuntime } from './types';
export type { JavaRuntime } from './types';

uses(table, 'hestia:game');

export function install(major: number, force: boolean, provider: string | null): Promise<JavaRuntime> {
  return invoke(table, 'hestia:game/java-install', 'install', [major, force, provider]) as Promise<JavaRuntime>;
}
