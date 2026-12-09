# A plugin's UI

*[← Writing a plugin](README.md)*

A plugin draws pages, entry tabs, widgets and actions in the desktop with a **UI module**: TypeScript and React built
with `@hestia/ui`. The module never touches the DOM. It runs in a worker inside a hidden, sandboxed frame, describes its
views with Hestia's elements, and the desktop draws them with its own components
([0013](../decisions/0013-plugin-ui-is-remote-rendering.md),
[0014](../decisions/0014-the-module-runs-in-a-worker-in-a-frame.md)).
Whatever the module draws looks and behaves like Hestia, and it reaches nothing but what its grant allows.

A plugin can be a module alone, a WASM component alone, or both in one package with one grant
([0015](../decisions/0015-the-bundle-is-signed-with-the-package.md)). The usual shape is both: the module draws and the
component does the work, through commands and requests ([below](#a-module-and-its-commands)).

## Getting started

```bash
hestia plugin new disk-usage --ui --sdk ~/src/hestia        # a component and a UI module
hestia plugin new player-count --ui-only --sdk ~/src/hestia # a UI module alone
```

`--sdk` names a Hestia checkout: `@hestia/ui` is not published yet, so the project depends on its `packages/ui` by
path, and `new --ui` refuses without it. The module's source is a Bun, Vite, React and TypeScript project in
`ui-src/`; its `vite.config.ts` uses `@hestia/ui/vite`, which builds the packaged `ui/` beside `plugin.toml`
(`ui/index.js` and `ui/hestia.json`, both generated; `ui/` is git-ignored). `hestia plugin dev` rebuilds and reinstalls
the plugin on every change and the desktop remounts what it shows; `check`, `pack` and `publish` build the module first
([the CLI](../cli.md), [testing](testing.md), [publishing](publishing.md)).

`ui/hestia.json` says what the module uses and registers (its [fields](manifest.md)). You never write it: the Vite
plugin derives it from the build, and `hestia plugin check` fails a stale `plugin.grant` against it
([the lockfile](grant.md)).

## Where a plugin draws

Every place a plugin draws is declared in `plugin.toml`, so the desktop lists it without starting any plugin code, and
the module registers a view for each id with `definePlugin`. `check` and the loader refuse a declared point nothing
serves and a registration the manifest lacks.

| Point          | Declared                                   | Shown as                                       |
|----------------|--------------------------------------------|------------------------------------------------|
| Sidebar page   | `[[contributes.pages]]`, `slot = "nav"`    | a sidebar item opening `/plugins/<id>/<page>`  |
| Entry tab      | `[[contributes.pages]]`, `slot = "entry"`  | a tab on each server or instance in your scope |
| Plugin section | `[[contributes.pages]]`, `slot = "detail"` | a section on the plugin's page, under its form |
| Action         | `[[contributes.actions]]`                  | a button on the library or an entry's menu     |
| Widget         | `[[contributes.widgets]]`                  | a card on the library or an entry's overview   |

An entry tab names its `kind`, `server` or `instance`. An action and a widget name their `target`, `library`, `server`
or `instance`, and an action takes an optional `icon` and `command` ([the manifest](manifest.md)).

```toml
[[contributes.pages]]
id = "disk"
title = "Disk"
slot = "entry"
kind = "server"

[[contributes.widgets]]
id = "online"
title = "Players online"
target = "library"
```

- **An entry-scoped point** gets its entry from the view the host drew, never from the module: `useContext().entry`,
  and `useRequest()` for a request about it. It is shown only for entries inside the plugin's
  [entries](permissions.md#entries).
- **An action** runs the named `command` as a job (the entry's id goes in the argument named after its kind when the
  command declares one), or, without one, the module's handler from `definePlugin({ actions })`.
- **A widget** is a host-drawn placeholder until the user activates it, so a library full of plugins starts no code.
  The card's "keep live" switch starts it at launch.
- **Settings** declared in the manifest are drawn by the host on the plugin's page and edited only there. A `detail`
  section is for what a form cannot express; it reads and writes the same values through
  `@hestia/ui/api/kernel/settings`.

## The author example

```tsx
import { definePlugin, Page, Table, t } from '@hestia/ui';
import { onServerChanged } from '@hestia/ui/api/servers/on-server-changed';
import { start } from '@hestia/ui/api/servers/server-control';
import { list, type Server } from '@hestia/ui/api/servers/server-read';
import { useEffect, useState } from 'react';

function Servers() {
  const [servers, setServers] = useState<Server[]>([]);
  useEffect(() => {
    list().then(setServers);
    return onServerChanged(() => list().then(setServers));
  }, []);
  return (
    <Page title={t('page.servers.title')}>
      <Table
        label={t('page.servers.table')}
        rows={servers}
        rowKey="id"
        columns={[
          { key: 'name' },
          { key: 'flavor' },
          { key: 'gameVersion' },
          { key: 'running' },
        ]}
        rowActions={[{ id: 'start', label: t('action.start') }]}
        onRowAction={({ action, key }) => {
          if (action === 'start') start(key);
        }}
      />
    </Page>
  );
}

export default definePlugin({ pages: { servers: Servers } });
```

It imports `server-read`, `server-control` and the `on-server-changed` topic, so its grant asks for `servers:read` and
`servers:control`, and nothing else.

## Elements

A module draws only Hestia's elements: text and layout (`Page`, `Text`, `Stack`, `Grid`, `Section`, `Tabs`), data
(`Table`, `List`, `Badge`, `Image`, `Empty`), controls (`Input`, `Select`, `Switch`, `Checkbox`, `Slider`, `Button` with
an optional `confirm`), `Dialog`, `Copy` and `Frame`. Each is defined once in `@hestia/ui`, which the desktop imports
too, so your types are the host's allowlist.

- **Properties are plain data.** A row action is `{ id, label }`, and its press arrives as an event carrying the action
  id and the row key (`onRowAction`), never a function prop or a render callback. Each event is an `on<Event>` prop.
- **You supply no styles.** The host draws every element with its own components, in its theme.
- **Host chrome names you.** A page and a `Dialog` carry the plugin's name and icon where your words could pass for
  Hestia's.
- **`Copy`** writes the clipboard only inside a press on it; at any other time it is dropped.
- **`navigate(path)`** opens one of your own pages, the library, Hestia's settings or an entry in your scope, and only
  within a few seconds of a press on one of your elements while one of your views is shown; anything else is a thrown
  `denied`.

## Calls

`@hestia/ui/api/<package>/<interface>` is generated from the WIT, one module per interface. Every function is async and
a failure is a thrown `HestiaError` whose `tag` is the `plugin-error` case (`denied`, `not-found`, `invalid`, `busy`,
...). What you call is what you are granted: each interface asks for the permission its table row gives it, and the
daemon decides every call ([0016](../decisions/0016-a-ui-module-calls-what-the-package-tables-leave-to-it.md),
[permissions](permissions.md#a-ui-module)). An interface you import but never call is not listed, so it asks for
nothing.

Some of `hestia:kernel` stays with WASM code (`secrets`, `programs`, `ipc`, `download`, `data`, `jobs`, `badge`, `log`
and `progress`); a module reaches them only by asking its component. Calls are held to limits per plugin: 8 in flight
and 50 a second (`busy` past either), a separate pool of 2 for calls that wait on a job, arguments of at most 256 KiB,
and 64 live subscriptions. Values cross as JSON shaped by the WIT: a `u64` is a `bigint`, a `list<u8>` a `Uint8Array`,
a variant `{ tag, val }` ([0012](../decisions/0012-wire-json-from-the-wit-table.md)).

`fetch` is the web API, made by the daemon under the network policy WASM code has: https to the hosts of your
`network:connect` grant, no cookies, an answer of at most 10 MiB within 30 s and a body of at most 256 KiB
([0017](../decisions/0017-a-ui-modules-fetch-runs-in-the-daemon-under-the-wasm-network-policy.md)). Using it, or drawing
an `Image` with a remote `src`, asks for `network:connect`; the hosts come from `plugin.toml`.

## A module and its commands

The module draws; the component does what needs WASM: a secret, a program, a download, a job, a badge. The module asks
it in two ways, both needing a component:

- `request(name, args)` calls the component's `ui-requests` export and returns its answer within 10 s; inside a view,
  `const request = useRequest()` asks about that view's entry, which the host adds (nothing in `args` can name one).
- `run(command, args)` starts one of the plugin's [commands](commands.md) as a job and settles when it ends.

```tsx
import {
  Button,
  definePlugin,
  Empty,
  HestiaError,
  run,
  Section,
  Text,
  t,
  useContext,
  useRequest,
} from '@hestia/ui';
import { useState } from 'react';

interface Usage {
  worlds: number;
}

function Disk() {
  const { entry } = useContext();
  const request = useRequest();
  const [usage, setUsage] = useState<Usage | null>(null);
  const [failure, setFailure] = useState<string | null>(null);

  const measure = () =>
    request<Usage>('usage').then(setUsage, (error: unknown) =>
      setFailure(error instanceof HestiaError ? error.tag : 'failed'),
    );

  return (
    <Section title={t('disk.title')}>
      {usage === null ? (
        <Empty title={failure ?? t('disk.unmeasured')} />
      ) : (
        <Text>{t('disk.worlds', { count: usage.worlds })}</Text>
      )}
      <Button label={t('disk.measure')} onPress={measure} />
      <Button
        label={t('disk.prune')}
        variant="danger"
        confirm={{ title: t('disk.prune.confirm') }}
        onPress={() => run('prune', { server: entry?.id })}
      />
    </Section>
  );
}

export default definePlugin({ pages: { disk: Disk } });
```

The component answers by implementing `hestia::UiRequests` (the `ui-requests` feature of `hestia-sdk`, exported with
`hestia::export!`): `request(entry, name, args)` gets the entry the host added, the request name and the arguments as
JSON text, and returns JSON text or a `plugin-error`. A badge on a sidebar page is set from WASM too: `set-badge` is
WASM-only.

## A plugin with no component

A package with `ui/` and no `plugin.wasm` is a whole plugin. It draws, calls the API, subscribes to events, fetches and
keeps settings; `request` and `run` answer `unsupported`, and an action cannot name a `command`.

```tsx
import { definePlugin, fetch, Text, t } from '@hestia/ui';
import { notify } from '@hestia/ui/api/kernel/notify';
import { get } from '@hestia/ui/api/kernel/settings';
import { useEffect, useState } from 'react';

async function players(): Promise<number> {
  const server = (await get('server')) ?? 'play.example.com';
  const answer = await fetch(
    `https://status.example.com/v1/${encodeURIComponent(server)}`,
  );
  if (!answer.ok) throw new Error(`status ${answer.status}`);
  const { online } = (await answer.json()) as { online: number };
  return online;
}

function Online() {
  const [online, setOnline] = useState<number | null>(null);
  useEffect(() => {
    players().then(setOnline);
  }, []);
  return (
    <Text variant="heading">
      {online === null
        ? t('online.loading')
        : t('online.now', { count: online })}
    </Text>
  );
}

export default definePlugin({
  widgets: { online: Online },
  actions: {
    refresh: async () => {
      await notify('info', t('online.now', { count: await players() }));
    },
  },
});
```

Its `plugin.toml` declares the `online` widget, the `refresh` action and `network:connect` with
`hosts = ["status.example.com"]`; the grant is derived from the module alone.

## Events

A topic is an `on-` interface of a package (`on-server-changed`, `on-instance-exited`, `on-content-changed`, ...). For a
module, each is a subscription: `onServerChanged(handler)` from `@hestia/ui/api/servers/on-server-changed` calls
`handler` with the event record and returns the function that ends it. Subscribing asks for the topic's own permission
(`servers:read` for `on-server-changed`), and the daemon delivers only events about entries in your scope. Hooks
(`before-server-start`, ...) need a verdict inside the start path, so they stay WASM.

## Pages of your own

The `Frame` element shows an `.html` file of your package's `assets/` for what the elements cannot draw: a chart, a
map, a canvas. It needs [`ui:frame`](permissions.md#pages-of-your-own-uiframe), which the user is told about, and runs
in an iframe sandboxed to scripts alone, under a bar that names your plugin, with scripts, styles and images only from
your `assets/`. `@hestia/ui/frame`'s `connect()` gives the page the module's calls under the same grant
([0018](../decisions/0018-a-frame-page-is-a-package-asset-under-ui-frame.md)). A page that never yields would freeze
the app, so Hestia restarts the window and pauses your plugin when one stops answering.

## Accessibility

Hestia's UI meets WCAG 2.2 AA, and a module cannot break it:

- **Accessible names are required.** `Image` needs `alt` (empty marks it decorative); `Input`, `Select`, `Switch`,
  `Checkbox`, `Slider`, `Table`, `List` and an icon-only `Button` need `label`; `Frame` needs `title`. A view missing
  one is refused by the types and by the host alike.
- **Roles, keyboard, focus, target size and contrast** are the host's components', never yours. Focus survives a
  re-render; a `Dialog` traps focus, closes on Escape and returns focus where it came from.
- **Reduced motion** is honoured by the host, and status you report (an `Empty` with an error, a `notify`) reaches a
  live region the host owns.

## Text and locales

Your catalogue is `messages/<locale>.json` at the package root (a flat key-to-template map), with one file for the
manifest's `default_locale` (`en` unless set). `t(key, args)` reads it for the user's locale, falls back to the default
locale and then to the key, and substitutes `{name}`. With a numeric `count`, `t` picks `key.<plural category>` (from
`Intl.PluralRules`, `key.other` as the fallback). The same catalogue serves the component's `messages.text`.
`useContext()` gives the locale, the text direction and the appearance; a locale change re-renders your views.

## Budgets

| Budget          | Limit                                             | Past it                                   |
|-----------------|---------------------------------------------------|-------------------------------------------|
| Entry script    | 512 KiB gzipped (`pack` and `check` measure it)   | `check` fails                             |
| Package members | 4 MiB unpacked                                    | the package is refused                    |
| A view          | 5 000 nodes; 256 KiB per update                   | the view shows a host error               |
| Responsiveness  | an answer to the host's ping within 5 s           | "not responding", then a fresh worker     |
| Repeated hangs  | 3 in 10 minutes                                   | the plugin's UI is paused until Resume    |
| Live frames     | 6 for all plugins; an idle one closes after 5 min | the idle one shown least recently closes  |

The entry is one self-contained classic script: no code splitting and no dynamic `import()`. The frame's policy blocks
both at run time, so `@hestia/ui/vite` builds a single chunk and `check` warns about an entry that seems to hold either.

## Versioning

Your module's hello names what it was built against: the element-schema version of `@hestia/ui` (`ui`) and each WIT
package it calls (`packages`). The host accepts a package on the same `0.y` line at a patch at or above yours, and the
element schema the same way; otherwise your views show "rebuild it or update Hestia" and no worker runs. Within a `0.y`
the element schema only grows (new elements, optional properties and events), so a rebuild is needed only across lines.
The manifest's `api` is the `hestia:kernel` entry of that table, and `check` fails a mismatch.

## While Hestia runs

- **Turned off** or **paused**, a plugin's pages, tabs and widgets stay in place as a host notice with the action that
  brings them back; uninstalled, they are gone.
- **An update** closes the old frame and remounts each shown view on the new bundle, with a notice. An update whose
  derived permissions grew waits for approval, and the old bundle keeps running under the old grant until then.
- **A grant change** applies from the next call; a point whose entry left your scope is hidden.
- **Testing**: `@hestia/ui/mock` runs a module against a scripted host in a test
  ([testing](testing.md#testing-a-ui-module)), and in developer mode the console of your module reaches the plugin log
  and the webview inspector is a button away.

## Decisions

- [0011](../decisions/0011-frame-isolation-is-proven-in-the-real-webviews.md): the frame's isolation is proven in the
  real webviews.
- [0012](../decisions/0012-wire-json-from-the-wit-table.md): how values cross as JSON.
- [0013](../decisions/0013-plugin-ui-is-remote-rendering.md): remote rendering with Hestia's own elements.
- [0014](../decisions/0014-the-module-runs-in-a-worker-in-a-frame.md): the worker in a hidden frame.
- [0015](../decisions/0015-the-bundle-is-signed-with-the-package.md): one signed package, a component optional.
- [0016](../decisions/0016-a-ui-module-calls-what-the-package-tables-leave-to-it.md): what a module may call, and how
  it is granted.
- [0017](../decisions/0017-a-ui-modules-fetch-runs-in-the-daemon-under-the-wasm-network-policy.md): `fetch` through
  the daemon.
- [0018](../decisions/0018-a-frame-page-is-a-package-asset-under-ui-frame.md): `Frame` pages under `ui:frame`.
