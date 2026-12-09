import {
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { basename, dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build, type Plugin, type ResolvedConfig, type Rolldown } from 'vite';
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

const SOURCES = ['.tsx', '.ts', '.jsx'];
const SCRIPT_SRC = /<script\b[^>]*\bsrc\s*=\s*["']([^"']+)["']/gi;
const PAGE_NAME = `${NAME}Page`;

function pagesOf(project: string): string[] {
  try {
    return readdirSync(join(project, 'assets'), { recursive: true })
      .map(String)
      .filter((name) => /\.html$/i.test(name))
      .map((name) => join(project, 'assets', name));
  } catch {
    return [];
  }
}

/** The classic scripts a page names that are built from a source beside them: `chart.js` from `chart.tsx`. */
function scriptsOf(page: string, assets: string) {
  const built = new Map<string, string>();
  for (const [, src] of readFileSync(page, 'utf8').matchAll(SCRIPT_SRC)) {
    const name = src.split(/[?#]/)[0];
    if (/^([a-z][a-z0-9+.-]*:|\/)/i.test(name) || !name.endsWith('.js'))
      continue;
    const out = resolve(dirname(page), name);
    if (relative(assets, out).startsWith('..')) {
      throw new Error(`${page} names a script outside assets/: ${src}`);
    }
    const source = SOURCES.map((ext) => out.slice(0, -3) + ext).find((path) =>
      existsSync(path),
    );
    if (source) built.set(out, source);
  }
  return built;
}

function usage(chunk: Rolldown.OutputChunk) {
  const kept = Object.entries(chunk.modules)
    .filter(([, module]) => module.renderedLength > 0)
    .map(([id]) => id);
  // A generated API module registers its package at its top level, so the bundle keeps it even
  // when no function of it is called; only a kept export asks for the interface.
  const used = Object.entries(chunk.modules)
    .filter(([, module]) => module.renderedExports.length > 0)
    .map(([id]) => apiOf(id))
    .filter((name) => name !== undefined);
  const fetches = kept.some((id) => resolve(id.split('?')[0]) === FETCH);
  const keeps = (name: string) =>
    Object.entries(chunk.modules).some(
      ([id, module]) =>
        resolve(id.split('?')[0]) === ELEMENTS &&
        module.renderedExports.includes(name),
    );
  if (fetches || keeps('Image')) used.push(OUTGOING);
  return { used, frame: keeps('Frame') };
}

function classic(entry: string, file: string, name: string) {
  return {
    outDir: dirname(file),
    emptyOutDir: false,
    minify: true,
    sourcemap: process.env.HESTIA_DEV === '1' ? ('inline' as const) : false,
    target: 'es2022',
    lib: {
      entry,
      formats: ['iife' as const],
      name,
      fileName: () => basename(file),
    },
    rolldownOptions: { output: { codeSplitting: false } },
  };
}

const AUTHORED = {
  define: { 'process.env.NODE_ENV': JSON.stringify('production') },
  oxc: { jsx: { runtime: 'automatic' as const } },
};

async function buildPage(
  entry: string,
  file: string,
  config: ResolvedConfig,
): Promise<string[]> {
  let used: string[] = [];
  await build({
    ...AUTHORED,
    root: dirname(entry),
    base: './',
    configFile: false,
    logLevel: 'silent',
    publicDir: false,
    resolve: { alias: config.resolve.alias, dedupe: config.resolve.dedupe },
    build: classic(entry, file, PAGE_NAME),
    plugins: [
      {
        name: 'hestia-page',
        generateBundle(_, bundle) {
          const chunk = Object.values(bundle).find((o) => o.type === 'chunk');
          if (chunk?.type === 'chunk') used = usage(chunk).used;
        },
      },
    ],
  });
  return used;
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
  let config: ResolvedConfig;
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
        ...AUTHORED,
        resolve: { dedupe: ['react', 'react-dom'] },
        build: classic(
          options.entry ?? 'src/index.tsx',
          join(project, entry),
          NAME,
        ),
      };
    },
    configResolved(resolved) {
      config = resolved;
    },
    async generateBundle(_, bundle) {
      const chunk = Object.values(bundle).find((file) => file.type === 'chunk');
      if (chunk?.type !== 'chunk') return;
      const { used, frame } = usage(chunk);
      const pages = pagesOf(project);
      const scripts = new Map<string, string>();
      for (const page of pages) {
        for (const [out, source] of scriptsOf(page, join(project, 'assets'))) {
          scripts.set(out, source);
        }
      }
      for (const [out, source] of scripts) {
        used.push(...(await buildPage(source, out, config)));
      }
      const found = describe(
        used,
        contributions(load(chunk.code), manifest),
        frame && pages.length > 0,
      );
      const file = join(project, 'ui', 'hestia.json');
      mkdirSync(dirname(file), { recursive: true });
      writeFileSync(file, `${JSON.stringify(found, null, 2)}\n`);
    },
  };
}
