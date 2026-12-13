# web

The UI for `hestia-desktop`. A plain client SPA — React 19, TanStack Router + Query, Tailwind v4 — rendered inside a
Tauri v2 webview. There is no Node server at runtime: Tauri opens the dev server in dev and bundles `dist/` in release.

## Layout

| Path              | What lives there                                               |
|-------------------|----------------------------------------------------------------|
| `src/features/`   | one directory per product area                                 |
| `src/components/` | shared components; `ui/` holds the shadcn primitives           |
| `src/routes/`     | file-based routes; `routeTree.gen.ts` is generated and tracked |
| `src/api/`        | the backend client; no React, swapped to mock the backend      |
| `src/hooks/`      | app-wide hooks not tied to one feature                         |
| `src/lib/`        | helpers and app setup (`cn`, the `QueryClient`)                |
| `messages/`       | the message catalogue, one file per root, per locale           |

Every feature has the same shape, and a directory only exists once it has
something in it:

```
features/<name>/
├── page.tsx          the route body; detail.tsx for a $id route
├── components/       presentational pieces
├── dialogs/          one file per dialog, named for what it does
├── hooks/            use-*.ts — stateful React
├── lib/              pure helpers, no React
├── tabs/             a detail page's tab bodies
└── <flow>/           a wizard: dialog.tsx · steps/ · its own hooks/ + lib/
```

Every multi-file directory carries an `index.ts` and is imported by directory,
never by file (`@/features/skins/components`); siblings import each other
relatively. Vocabulary two features share lives in `features/shared/`, which is
a leaf: nothing under `shared/` may import a feature, so the feature graph stays
acyclic.

Routes are thin: a route file mounts the feature's `page.tsx`.

shadcn components are added with `bunx shadcn add <name>` (style `base-lyra`,
Phosphor icons, theme tokens in `src/styles.css`).

## Working on it

```bash
bun install
bun run generate:messages   # src/paraglide/ — generated, untracked, imported
bun run dev                 # browser
```

`generate:messages` comes first: the app imports from `src/paraglide/`, which is compiled from `messages/` and never
committed, so a typecheck or build before it fails on unresolved imports.

## Checks

```bash
bun run check       # biome: lint + format
bun run typecheck   # tsc --noEmit
bun run build
```
