import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import type { Plugin } from 'vite';
import { table } from './api/table';
import { load, NAME, type Registered } from './sandbox';
import { KERNEL_VERSION, UI_VERSION } from './version';

export interface Options {
  /** The directory with `plugin.toml` and the packaged `ui/`; the Vite project's parent by default. */
  project?: string;
  /** The module's source entry, relative to the Vite root. */
  entry?: string;
}

const DEFAULT_ENTRY = 'ui/index.js';
const SOURCE = dirname(fileURLToPath(import.meta.url));
const API = join(SOURCE, 'api');
const FETCH = join(SOURCE, 'fetch.ts');
const ELEMENTS = join(SOURCE, 'elements.tsx');
const SLOTS = ['nav', 'entry', 'detail'] as const;
const KERNEL = 'hestia:kernel';
const HTTP = 'wasi:http';
const HTTP_VERSION = '0.2.6';
const OUTGOING = `${HTTP}/outgoing-handler`;

type Slot = (typeof SLOTS)[number];

interface Manifest {
  ui_entry?: string;
  contributes?: { pages?: { id?: string; slot?: string }[] };
}

const interfaces = new Set(table.functions.map((fn) => fn.interface));
const topics = new Set(table.topics.map((topic) => topic.interface));

function parseManifest(text: string): Manifest {
  const toml = (
    globalThis as { Bun?: { TOML: { parse(text: string): unknown } } }
  ).Bun?.TOML;
  if (!toml) {
    throw new Error(
      'the Hestia Vite plugin reads plugin.toml with Bun; run the build with `bun run --bun vite build`',
    );
  }
  return toml.parse(text) as Manifest;
}

function slotsOf(manifest: Manifest): Map<string, string> {
  const slots = new Map<string, string>();
  for (const { id, slot } of manifest.contributes?.pages ?? []) {
    if (id !== undefined && slot !== undefined) slots.set(id, slot);
  }
  return slots;
}

function apiOf(id: string): string | undefined {
  const path = resolve(id.split('?')[0]);
  if (!path.startsWith(API) || !path.endsWith('.ts')) return undefined;
  const [pkg, name] = path.slice(API.length + 1, -3).split(/[\\/]/);
  const interfaceName = `hestia:${pkg}/${name}`;
  return interfaces.has(interfaceName) || topics.has(interfaceName)
    ? interfaceName
    : undefined;
}

function contributions(registered: Registered, manifest: Manifest) {
  const declared = slotsOf(manifest);
  const pages: Record<Slot, string[]> = { nav: [], entry: [], detail: [] };
  for (const id of Object.keys(registered.pages ?? {})) {
    const slot = declared.get(id);
    if (!SLOTS.includes(slot as Slot)) {
      throw new Error(
        `page '${id}' is registered by the module, but plugin.toml declares no [[contributes.pages]] with that id and a slot`,
      );
    }
    pages[slot as Slot].push(id);
  }
  return {
    pages,
    actions: Object.keys(registered.actions ?? {}),
    widgets: Object.keys(registered.widgets ?? {}),
  };
}

function hasPage(project: string): boolean {
  try {
    return readdirSync(join(project, 'assets'), { recursive: true }).some(
      (name) => /\.html$/i.test(String(name)),
    );
  } catch {
    return false;
  }
}

function describe(
  used: Iterable<string>,
  registered: ReturnType<typeof contributions>,
  frame: boolean,
) {
  const names = [...new Set(used)].sort();
  const packages: Record<string, string> = { [KERNEL]: KERNEL_VERSION };
  for (const name of names) {
    const pkg = name.slice(0, name.indexOf('/'));
    const version = pkg === HTTP ? HTTP_VERSION : table.versions?.[pkg];
    if (version !== undefined) packages[pkg] = version;
  }
  return {
    schemaVersion: 1,
    ui: UI_VERSION,
    packages: Object.fromEntries(Object.entries(packages).sort()),
    interfaces: names.filter((name) => !topics.has(name)),
    topics: names.filter((name) => topics.has(name)),
    contributions: registered,
    ...(frame && { frame }),
  };
}

/**
 * Builds the module as one classic script the frame's worker can start (no chunks, no dynamic import) at the
 * path `plugin.toml` names, and writes `ui/hestia.json` beside it from what the build saw.
 */
export function hestia(options: Options = {}): Plugin {
  let project = '';
  let entry = '';
  let manifest: Manifest = {};
  return {
    name: 'hestia',
    config(user) {
      const root = resolve(user.root ?? process.cwd());
      project = resolve(root, options.project ?? '..');
      manifest = parseManifest(
        readFileSync(join(project, 'plugin.toml'), 'utf8'),
      );
      entry = manifest.ui_entry ?? DEFAULT_ENTRY;
      return {
        define: { 'process.env.NODE_ENV': JSON.stringify('production') },
        oxc: { jsx: { runtime: 'automatic' } },
        resolve: { dedupe: ['react', 'react-dom'] },
        build: {
          outDir: dirname(join(project, entry)),
          emptyOutDir: false,
          minify: true,
          sourcemap: process.env.HESTIA_DEV === '1' ? 'inline' : false,
          target: 'es2022',
          lib: {
            entry: options.entry ?? 'src/index.tsx',
            formats: ['iife'],
            name: NAME,
            fileName: () => basename(entry),
          },
          rolldownOptions: { output: { codeSplitting: false } },
        },
      };
    },
    generateBundle(_, bundle) {
      const chunk = Object.values(bundle).find((file) => file.type === 'chunk');
      if (chunk?.type !== 'chunk') return;
      const kept = Object.entries(chunk.modules)
        .filter(([, module]) => module.renderedLength > 0)
        .map(([id]) => id);
      const used = kept.map(apiOf).filter((name) => name !== undefined);
      const fetches = kept.some((id) => resolve(id.split('?')[0]) === FETCH);
      const keeps = (name: string) =>
        Object.entries(chunk.modules).some(
          ([id, module]) =>
            resolve(id.split('?')[0]) === ELEMENTS &&
            module.renderedExports.includes(name),
        );
      if (fetches || keeps('Image')) used.push(OUTGOING);
      const found = describe(
        used,
        contributions(load(chunk.code), manifest),
        keeps('Frame') && hasPage(project),
      );
      const file = join(project, 'ui', 'hestia.json');
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, `${JSON.stringify(found, null, 2)}\n`);
    },
  };
}
