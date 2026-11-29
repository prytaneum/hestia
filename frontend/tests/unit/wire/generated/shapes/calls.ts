// Generated from the WIT by scripts/gen-wire.sh. Do not edit.
import { invoke } from '#/wire/client';
import { table } from '../table';
import type { Sample } from './types';

export function echo(value: Sample, again: Sample | null): Promise<Sample> {
  return invoke(table, 'test:shapes/calls', 'echo', [value, again]) as Promise<Sample>;
}

export function size(payload: Uint8Array): Promise<bigint> {
  return invoke(table, 'test:shapes/calls', 'size', [payload]) as Promise<bigint>;
}

export function build(name: string): Promise<void> {
  return invoke(table, 'test:shapes/calls', 'build', [name]) as Promise<void>;
}
