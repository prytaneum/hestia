import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';
import { expect, it } from 'vitest';
import { hestia } from '../src/vite';

const src = fileURLToPath(new URL('../src', import.meta.url));
const root = fileURLToPath(new URL('./author', import.meta.url));

const MANIFEST = `id = "demo"
name = "Demo"
version = "0.1.0"

[[contributes.pages]]
id = "servers"
title = "Servers"
slot = "nav"
`;

async function built(manifest: string, entry = 'example.tsx') {
  const project = mkdtempSync(join(tmpdir(), 'hestia-ui-'));
  writeFileSync(join(project, 'plugin.toml'), manifest);
  await build({
    root,
    configFile: false,
    logLevel: 'silent',
    resolve: {
      alias: [
        { find: /^@hestia\/ui$/, replacement: join(src, 'index.ts') },
        { find: /^@hestia\/ui\/api\/(.*)$/, replacement: `${src}/api/$1.ts` },
      ],
    },
    plugins: [hestia({ project, entry })],
  });
  return project;
}

it('writes the one-file entry and the hestia.json of what the module imports and registers', async () => {
  const project = await built(MANIFEST);
  const module = JSON.parse(
    readFileSync(join(project, 'ui/hestia.json'), 'utf8'),
  );
  expect(module).toEqual({
    schemaVersion: 1,
    ui: '0.1.0',
    packages: { 'hestia:kernel': '0.1.0', 'hestia:servers': '0.1.0' },
    interfaces: ['hestia:servers/server-control', 'hestia:servers/server-read'],
    topics: ['hestia:servers/on-server-changed'],
    contributions: {
      pages: { nav: ['servers'], entry: [], detail: [] },
      actions: [],
      widgets: [],
    },
  });
  const entry = readFileSync(join(project, 'ui/index.js'), 'utf8');
  expect(entry).not.toMatch(/\bimport\s*\(|\beval\s*\(|\bnew\s+Function\b/);
  expect(entry).not.toMatch(/^\s*(import|export)\b/m);
});

it('lists the fetch a module makes, and not an API function it imports but never calls', async () => {
  const project = await built(MANIFEST, 'fetching.tsx');
  const module = JSON.parse(
    readFileSync(join(project, 'ui/hestia.json'), 'utf8'),
  );
  expect(module.interfaces).toEqual(['wasi:http/outgoing-handler']);
  expect(module.packages).toEqual({
    'hestia:kernel': '0.1.0',
    'wasi:http': '0.2.6',
  });
  expect(module.contributions.actions).toEqual(['load']);

  const idle = await built(MANIFEST, 'idle.tsx');
  const unlisted = JSON.parse(
    readFileSync(join(idle, 'ui/hestia.json'), 'utf8'),
  );
  expect(unlisted.interfaces).toEqual([]);
  expect(unlisted.packages).toEqual({ 'hestia:kernel': '0.1.0' });
});

it('reads the manifest as TOML: single quotes, and a commented table header', async () => {
  const project = await built(`# [[contributes.pages]]
ui_entry = 'ui/main.js'

[[contributes.pages]]
id = 'servers'
slot = 'nav'
`);
  const module = JSON.parse(
    readFileSync(join(project, 'ui/hestia.json'), 'utf8'),
  );
  expect(module.contributions.pages.nav).toEqual(['servers']);
  expect(readFileSync(join(project, 'ui/main.js'), 'utf8')).not.toBe('');
});

it('writes the entry where the manifest says and refuses a page its manifest does not slot', async () => {
  const project = await built(`ui_entry = "ui/main.js"\n${MANIFEST}`);
  expect(readFileSync(join(project, 'ui/main.js'), 'utf8')).not.toBe('');
  await expect(built(MANIFEST.replace('"servers"', '"other"'))).rejects.toThrow(
    "page 'servers' is registered by the module",
  );
});
