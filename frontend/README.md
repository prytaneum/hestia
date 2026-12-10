# frontend

The UI for `hestia-desktop`. A plain client SPA — React 19, TanStack Router + Query, Tailwind v4 — rendered inside a
Tauri v2 webview. There is no Node server at runtime: Tauri opens the dev server in dev and bundles `dist/` in release.

Everything the UI knows comes from the daemon over the shell's one generic
`ipc_call` bridge. See [../docs/architecture/frontends.md](../docs/architecture/frontends.md)
for the design and [../docs/contributing.md](../docs/contributing.md) for the copy-and-adapt recipes and the
queries-layer guide.

## Layout

| Path              | What lives there                                               |
|-------------------|----------------------------------------------------------------|
| `src/api/`        | typed daemon calls, one namespace per domain, over `core/`     |
| `src/queries/`    | React Query bindings 1:1 with `api/`; `core/` and the job store |
| `src/app/`        | the shell around the routes: sidebar, bars, overlays           |
| `src/features/`   | one directory per product area                                 |
| `src/components/` | `ui/`, `form/`, `layout/`, `controls/`, `display/`             |
| `src/routes/`     | file-based routes; `routeTree.gen.ts` is generated and tracked |
| `src/hooks/`      | app-wide hooks not tied to one feature                         |
| `src/lib/`        | feature-free helpers — formatting, logging, paths              |
| `src/mock/`       | the browser fixture daemon — dev only, stripped from release   |
| `messages/`       | the message catalogue, one file per root, per locale           |
| `tests/`          | `unit/` and `integration/`, over the harness in `support/`     |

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

A feature's `index.ts` is its public entry: routes, `app/` and other features
import `@/features/<name>`, never a file inside it. Within a feature, siblings
import each other by relative file path. The feature graph has no cycles:
`entry` is what a server and an instance both are, `launch` is starting an
instance, and a component with no feature goes to `components/`. A feature
module must not do anything when imported: the build drops modules nothing
names.

## Working on it

```bash
bun install
bun run generate:messages   # src/paraglide/ — generated, untracked, imported
bun run dev                 # browser, against the fixture daemon in src/mock
```

`generate:messages` comes first: the app imports from `src/paraglide/`, which is compiled from `messages/` and never
committed, so a typecheck or build before it fails on unresolved imports. For the real thing, `scripts/run.sh --desktop`
from the repo root runs the Tauri shell against a live daemon.

## Checks

The same chain CI runs, in this order:

```bash
bun run check       # biome: lint + format
bun run typecheck   # tsc --noEmit
bun run test        # vitest
bun run build
```

Tests are split by what they touch: `unit/` is pure logic, and `integration/`
renders through `tests/support` — the app's real query client plus the
`src/mock` fixture daemon, so there is no second set of fakes to drift.
