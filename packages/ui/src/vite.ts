import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { basename, dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createContext, runInContext } from 'node:vm';
import type { Plugin } from 'vite';
import { table } from './api/table';
import { KERNEL_VERSION, UI_VERSION } from './version';

export interface Options {
  /** The directory with `plugin.toml` and the packaged `ui/`; the Vite project's parent by default. */
  project?: string;
  /** The module's source entry, relative to the Vite root. */
  entry?: string;
}

const NAME = 'HestiaModule';
const DEFAULT_ENTRY = 'ui/index.js';
const API = join(dirname(fileURLToPath(import.meta.url)), 'api');
const SLOTS = ['nav', 'entry', 'detail'] as const;
const KERNEL = 'hestia:kernel';

type Slot = (typeof SLOTS)[number];

interface Registered {
  pages?: Record<string, unknown>;
  widgets?: Record<string, unknown>;
  actions?: Record<string, unknown>;
}

const interfaces = new Set(table.functions.map((fn) => fn.interface));
const topics = new Set(table.topics.map((topic) => topic.interface));

function entryOf(manifest: string): string {
  return /^ui_entry\s*=\s*"([^"]+)"/m.exec(manifest)?.[1] ?? DEFAULT_ENTRY;
}

/** Reads only the `[[contributes.pages]]` tables, which is all the slot of a page needs. */
function slotsOf(manifest: string): Map<string, string> {
  const slots = new Map<string, string>();
  let page: { id?: string; slot?: string } | undefined;
  for (const raw of manifest.split('\n')) {
    const line = raw.trim();
    if (line.startsWith('[')) {
      page = line === '[[contributes.pages]]' ? {} : undefined;
      continue;
    }
    const field = /^(id|slot)\s*=\s*"([^"]*)"/.exec(line);
    if (!page || !field) continue;
    page[field[1] as 'id' | 'slot'] = field[2];
    if (page.id !== undefined && page.slot !== undefined) {
      slots.set(page.id, page.slot);
    }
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

function load(code: string): Registered {
  const context = createContext({ console, TextEncoder, TextDecoder });
  let value: { default?: Registered } & Registered;
  try {
    value = runInContext(`${code}\n;${NAME}`, context, { timeout: 5000 });
  } catch (error) {
    throw new Error(
      `the module could not be loaded to read what it registers: ${error instanceof Error ? error.message : error}`,
    );
  }
  const plugin = value?.default ?? value;
  if (typeof plugin !== 'object' || plugin === null) {
    throw new Error('the module must export what `definePlugin` returned');
  }
  return plugin;
}

function contributions(registered: Registered, manifest: string) {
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

function describe(
  used: Iterable<string>,
  registered: ReturnType<typeof contributions>,
) {
  const names = [...new Set(used)].sort();
  const packages: Record<string, string> = { [KERNEL]: KERNEL_VERSION };
  for (const name of names) {
    const pkg = name.slice(0, name.indexOf('/'));
    const version = table.versions?.[pkg];
    if (version !== undefined) packages[pkg] = version;
  }
  return {
    schemaVersion: 1,
    ui: UI_VERSION,
    packages: Object.fromEntries(Object.entries(packages).sort()),
    interfaces: names.filter((name) => !topics.has(name)),
    topics: names.filter((name) => topics.has(name)),
    contributions: registered,
  };
}

/**
 * Builds the module as one classic script the frame's worker can start (no chunks, no dynamic import) at the
 * path `plugin.toml` names, and writes `ui/hestia.json` beside it from what the build saw.
 */
export function hestia(options: Options = {}): Plugin {
  let project = '';
  let entry = '';
  let manifest = '';
  return {
    name: 'hestia',
    config(user) {
      const root = resolve(user.root ?? process.cwd());
      project = resolve(root, options.project ?? '..');
      manifest = readFileSync(join(project, 'plugin.toml'), 'utf8');
      entry = entryOf(manifest);
      const developing = process.env.HESTIA_DEV === '1';
      return {
        define: { 'process.env.NODE_ENV': JSON.stringify('production') },
        oxc: { jsx: { runtime: 'automatic' } },
        resolve: { dedupe: ['react', 'react-dom'] },
        build: {
          outDir: dirname(join(project, entry)),
          emptyOutDir: false,
          minify: !developing,
          sourcemap: developing ? 'inline' : false,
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
      const used = [...this.getModuleIds()]
        .map(apiOf)
        .filter((name) => name !== undefined);
      const found = describe(used, contributions(load(chunk.code), manifest));
      const file = join(project, 'ui', 'hestia.json');
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, `${JSON.stringify(found, null, 2)}\n`);
    },
  };
}
