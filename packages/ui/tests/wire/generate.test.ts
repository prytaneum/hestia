import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { expect, it } from 'vitest';
import { generate } from '#/wire/generate';
import { table } from './fixture';

const GENERATED = join(import.meta.dirname, 'generated');

it('the checked-in client is what the generator makes of the table', () => {
  const files = generate(table, {
    client: '#/wire/client',
    codec: '#/wire/codec',
  });
  expect(Object.keys(files).sort()).toEqual([
    'shapes/calls.ts',
    'shapes/on-sample-changed.ts',
    'shapes/types.ts',
    'table.ts',
  ]);
  for (const [name, source] of Object.entries(files)) {
    const file = join(GENERATED, name);
    if (process.env.HESTIA_GEN_WIRE) {
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, source);
    }
    expect(
      readFileSync(file, 'utf8'),
      `${name} is stale: run scripts/gen-wire.sh`,
    ).toBe(source);
  }
});
