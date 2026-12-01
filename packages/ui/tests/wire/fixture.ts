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

const read = (name: string) =>
  JSON.parse(readFileSync(join(WIRE, name), 'utf8'));

export const table: Table = read('shapes.json');

/** The table the daemon serves a UI module, generated from the WIT by `crates/kernel/tests/wire.rs`. */
export const uiTable: Table = JSON.parse(
  readFileSync(join(WIRE, '..', '..', 'src', 'wire', 'ui.json'), 'utf8'),
);

export const vectors: {
  valid: Record<string, unknown>[];
  invalid: {
    pointer: string;
    at?: string;
    value?: unknown;
    remove?: boolean;
    why: string;
  }[];
} = read('vectors.json');
