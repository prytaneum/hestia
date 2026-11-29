import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Table } from '#/wire/codec';

const WIRE = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
  'crates',
  'kernel',
  'tests',
  'wire',
);

const read = (name: string) => JSON.parse(readFileSync(join(WIRE, name), 'utf8'));

/** Shared with the kernel's Rust tests: the same wire table and vectors. */
export const table: Table = read('shapes.json');

export const vectors: {
  valid: Record<string, unknown>[];
  invalid: {
    pointer: string;
    value?: unknown;
    remove?: boolean;
    why: string;
  }[];
} = read('vectors.json');
