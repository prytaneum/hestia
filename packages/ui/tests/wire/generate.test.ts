import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { expect, it } from 'vitest';
import { generate } from '#/wire/generate';
import { table, uiTable } from './fixture';

const GENERATED = join(import.meta.dirname, 'generated');
const API = join(import.meta.dirname, '..', '..', 'src', 'api');

function matches(directory: string, files: Record<string, string>) {
  for (const [name, source] of Object.entries(files)) {
    const file = join(directory, name);
    if (process.env.HESTIA_GEN_WIRE) {
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, source);
    }
    expect(
      readFileSync(file, 'utf8'),
      `${name} is stale: run scripts/gen-wire.sh`,
    ).toBe(source);
  }
}

it('the checked-in API is what the generator makes of the daemon table, topics included and no hook', () => {
  const files = generate(uiTable, {
    client: '#/wire/client',
    codec: '../wire/codec',
  });
  matches(API, files);
  const modules = Object.keys(files).filter((name) => name !== 'table.ts');
  expect(modules.length).toBeGreaterThan(10);
  expect(modules.filter((name) => /\/before-/.test(name))).toEqual([]);
  expect(
    modules.filter((name) => /\/(secrets|programs|data|jobs)\./.test(name)),
  ).toEqual([]);
  expect(files['servers/on-server-changed.ts']).toContain(
    'export function onServerChanged(',
  );
});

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
  matches(GENERATED, files);
});
