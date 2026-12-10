# Front-ends

*[← Architecture](../architecture.md)*

Three ways to drive one daemon. None links the engine; all go through [`client`](wire.md#client-the-typed-sdk) over the
socket.

```mermaid
flowchart LR
    CLI["hestia<br/>clap + ratatui"] <--> D["hestiad"]
    DESK["hestia-desktop<br/>Tauri v2 + React"] <--> D
    TRAY["tray<br/>tray-icon + tao"] <--> D
    D -->|"spawns on serve"| TRAY
    TRAY -->|"Open"| DESK
    DESK -->|"starts at launch"| D
```

Each front-end declares what it means by an ambiguous action. The CLI asks before stopping a daemon with workloads
running; the tray and desktop leave workloads running, because a menu item cannot ask.

# CLI: hestia

A thin client on clap's derive API. `main.rs` defines a `Command` enum; each variant is a module under `commands/`
exposing a `Subcommand` and a `run()`. A domain with many verbs is a directory whose `mod.rs` holds only grammar and
dispatch. What several commands share is in `support/`, and `ui/` draws. The user reference is
[cli.md](../cli.md).

## Grammar

Noun-first and **entry-first**: catalogue verbs read `hestia server create|list|versions|flavors`, and anything acting on
an entry names it once, right after the noun.

```
hestia server smp start
hestia server smp config set memory 4G
hestia instance modded mod add sodium
```

clap models this with an `external_subcommand` variant on the noun: an unrecognised first token, the entry name, is
captured and re-parsed by a `no_binary_name` parser, so per-entry actions keep full help and validation.

Two shortcuts sit on top: `hestia play [instance]` and verb-first `hestia start|stop|restart|logs|rename <name>`, which
resolves a name across both registries. Everything scriptable also has the explicit noun-first form.

A command of a disabled built-in plugin fails with `plugin 'servers' is disabled` and the hint to run `hestia plugin
enable servers` (`ErrorInfo::hint`). The verb-first shortcuts search only the kinds whose plugin is enabled, and a name
that matches none adds that hint for each disabled kind.

- **Edition first.** `server create` takes `--edition java|bedrock` (default `java`) and the wizard asks for it before
  the provider, skipping the step when only one is offered. The CLI labels lists `allowlist` or `whitelist` by edition
  and takes the listed-name property from the catalogue's `nameKey`, never from a flavor table.
- **Interactive when it can be.** Anything a `create` needs but was not given is asked on a terminal; piped invocations
  error naming the flag to pass.
- **Every daemon capability gets a scriptable verb, or a written reason it has none.** Skins are the documented
  exception. A channel with no verb is fine when the architecture says why and a bug when it does not.

## Connection, flags and exit codes

Global `--verbose`, `--quiet`, `--json` and `--home` sit on the root. `--home` is exported as `$HESTIA_HOME` and only
takes effect when `hestia daemon start` spawns the daemon. No command auto-spawns: `connect()` and `connect_running()`
need a running daemon; `start()`, behind `daemon start`, spawns it. `-vv` shows every frame (channel, correlation id,
size, round trip), never payloads.

A state query answers through its exit code, in systemd's vocabulary (`cli/src/exit.rs`):

| Code | Meaning                                         |
|------|-------------------------------------------------|
| 0    | did what was asked, or the subject is running   |
| 3    | answered, and the subject is not running        |
| 1    | the command failed                              |
| 2    | usage (clap's own)                              |

Only verbs that assert one subject's running-ness produce 3 (`daemon status`, `server <name> status`).

## Presentation

Commands never print directly. They build a `View` (`Line`, `Note`, `Detail`, `Status`, `Table`, `Warning`, `Empty`,
`Json`) and hand it to `ui::show`.

- **`--json`** is decided in one place (`ui/json.rs`): `ui::show` collects every view into one `{data, warnings}`
  document written when the command ends. A table carries stable column keys; `Empty` prints a note for a person and
  `[]` for a script. `is_interactive()` is false under `--json`, so prompts take their no-terminal error and progress is
  silent. See [cli.md](../cli.md).
- **Cells.** A table or detail value is a `Cell` (`ui/cell.rs`) with a human face and a typed value
  (`Cell::bytes`, `seconds`, `time`, `flag`, `token`, `list`), so nothing is parsed back out of display text.
- **Failures** print the error and, when there is one, the next step (`ui/failure.rs`), derived from
  `ErrorInfo::hint`, which is never sent on the wire. The desktop words its own hint from the same tag.
- **Fullscreen sessions** (`ui/session/`): an RAII `TerminalGuard` for raw mode and the alternate screen (released on
  drop, including panic), an event loop (50 ms poll, drain-before-redraw, resize re-wrap) and an 80x24 minimum notice. A
  surface implements the `Screen` trait (`draw`, `on_key`, `on_mouse`, `on_event`, `tick`) and composes
  `ui/components/` (`TextInput`, `SelectList`, `LogView`, `Picker`, the gauge). A session with async input is fed by a
  driver future through an mpsc channel; its outcome prints plainly after the terminal is restored.
- **Prompts and streams** (`ui::prompt`, `input`, `confirm`, the `logs -f` follower) are not widgets: they print to
  scrollback so output stays searchable. Progress with no interaction is one stderr line rewritten in place.
- Piped or redirected, surfaces degrade to plain text and widgets to arguments. Bare `hestia` prints help today; the
  intended end state is a full-screen TUI over the same `Screen`s and `View`s.

---

# Desktop: hestia-desktop

A Tauri v2 shell hosting the React frontend in the root `frontend/`, behind the same one-way boundary as the CLI. The
webview runs under a Content Security Policy that allows no remote host.

## The Rust shell is a pipe

The wiring is one seam, `src/bridge.rs`:

- a shared `Client` as Tauri managed state, started at shell launch, so opening the app brings its daemon up;
- **one generic** `ipc_call(channel, payload, timeout_ms)` through the session's `call_raw` (no timeout means
  `DEFAULT_TIMEOUT`; the TS layer names the contract's);
- event forwarding: an unscoped session listener subscribes to every daemon event and re-emits each as a
  `hestia:event` webview event.

A watcher notices a lost daemon, emits `hestia:connection` transitions and reconnects passively. **Reconnection never
spawns**: a daemon stopped during the session was stopped on purpose. While down, the bridge answers `connection_lost`
from held state, so a burst of reads costs one socket attempt per watch interval.

Beside the bridge, `src/` holds `proxy.rs` (the `hestia-image` scheme) and `token.rs` (the launch token and random
source), `frame/` (plugin frame isolation: the `hestia-plugin` scheme, the navigation wall, the hang watch and the
isolation probe), `webview/` (the console, CORS and restart reach-ins into WebKitGTK) and `commands/`.

Everything else the shell answers is there because only the shell process can do it:

| Command                                  | Why it is not generic                                                                         |
|------------------------------------------|-----------------------------------------------------------------------------------------------|
| `account_login_sisu` (`auth.rs`)         | Microsoft sign-in completes by reading a native webview window's redirect URL                 |
| `prefs_list\|set\|remove` (`prefs.rs`)   | UI state in `<data_home>/prefs.json`, never crossing the socket                               |
| `icons_allow`, `screenshots_allow`       | widen the asset protocol's scope to entry icons and `instances/<slug>/data/screenshots`       |
| `crash_report`, `log_write`              | a webview error kills the UI without touching the Rust stack                                  |
| `open_path`, `open_url` (`opener.rs`)    | the host's default handler must start with the host's environment (AppImage)                  |
| `open_inspector` (`inspector.rs`)        | opens the webview inspector; only debug builds and the `inspector` feature compile it in      |
| `hestia-image` scheme (`proxy.rs`)       | serves `image.fetch`: `u=` and `s=`, `r=` and `p=`, or `p=` with `u=` or `a=` and `d=`; every request carries the launch token `t=` (`image_token`) |
| `frame_shown`, `frame_visible`, `frame_beat`, `frame_hung` (`frame/watchdog.rs`) | the watch over a shown `Frame` page: which plugins, whether the document is hidden, a heartbeat, and who hung before a restart |
| `image_token` (`token.rs`)                | hands the app page the random token of this launch; a plugin's frame or page never gets it    |
| `hestia-plugin` scheme (`frame/mod.rs`)  | serves a plugin's frame document and its `Frame` pages (`plugin.ui.frame`, `plugin.ui.asset`) |
| `pending_archive`                         | hands the webview the `.hestia` archive the app was opened with                               |
| `splash_stage`, `splash_state`           | the boot the launch splash renders (below)                                                    |
| `start_daemon`, `relaunch_daemon`        | the `Client::start()` spawn path behind the offline overlay and after a restart or home move  |

**Diagnostics.** `lib/log.ts` forwards warnings and errors to the desktop's `latest.log` (target `ui`). `lib/crash.ts`
writes a crash report for every error a React boundary catches or misses (the root's `onCaughtError` and
`onUncaughtError`, so router boundaries count), every uncaught error and rejection, and logs a route module that failed
once and was reloaded. A dev build on Linux pipes each webview's console to the terminal (`webview/console.rs`), the one
place WebKitGTK names a resource that failed to load, and the dev server logs failed and aborted requests
(`frontend/build/request-log.ts`).

**The launch splash** (`splash.rs`, `frontend/splashscreen.html`) shows the real boot, with no minimum time. Both windows
start hidden. The main window is revealed once three stages have finished: the daemon is serving (the bridge reports
whether it is connecting to one or starting one, and a failed start still settles it so the app opens on its offline
view), the first route has rendered (`onRendered`), and the queries that route mounted have settled. The splash appears
only when boot outlasts 300 ms, so reopening the app on a running daemon opens straight into it. It renders each
`hestia:boot` push and pulls `splash_state` on load. A 10 s backstop reveals the app if the webview never reports.

## The frontend

```mermaid
flowchart TD
    UI["features/ + routes/"] --> Q["queries/<br/>TanStack Query, one module per domain"] --> API["api/<br/>typed functions over ipc_call"] --> BR["bridge.rs"]
    T["api/types/ (generated by ts-rs)"] -.-> API
    BR -.->|"hestia:event"| BUS["event bus"] --> Q
```

**`api/`**: `core/` holds the `ipc_call` wrapper, the event bus and a `runJob` driver mirroring `Session::run_job`
(client-generated job id, subscribe before start). `types/` is generated from `proto` (ts-rs payloads, plus
`channels.ts`). `call('server.status', ...)` takes params and returns results from the `Channels` table and applies the
contract's timeout; `runJob` resolves with the `Done` payload; `onDaemonEvent` payloads are narrowed by topic. One
module per domain mirrors the client facades. The browser mock's handlers and `queries/core/invalidation.ts` are typed
against the same tables, so a renamed channel or drifted fixture fails typecheck.

**`queries/`**: one module per domain, for channels a screen uses, over the layer's plumbing in `core/` (the client,
keys, `mutation()`, invalidation, daemon events and connection state) and the job store in `jobs/`. Each domain module
exports **factories** (options objects, not
hooks: `serverQueries.detail(id)`, `serverMutations.start(id)`) passed to TanStack's `useQuery` and `useMutation`, so one
definition serves a component, a route loader and an imperative fetch. A named hook exists only where a factory cannot
express it (a read composing two sources, or one accumulating live events).

- Keys come from one hierarchical factory, always by **stable entry id**, with sub-resources nested under `detail(id)`.
- Long operations are **job mutations** through a global job store, so an activity surface sees every in-flight job,
  surviving unmount and navigation. The store alone reports a job's outcome.
- Freshness: mutations invalidate their own key prefixes on settle, and `queries/core/invalidation.ts` maps daemon topics (a
  finished job by start channel, a `changed` event by scope) to prefixes, so CLI, tray and schedule changes land without
  polling. A reconnect invalidates everything.
- Streaming is hooks too (`useConnection()`, `useDaemonEvent(topic, handler)`, log hooks). Components never touch the
  event bus.

**`features/` and `routes/`**: pages for the library, servers, instances, content browse, skins and settings,
over a shell with an offline overlay, a first-run sign-in prompt and route guards for the account-gated instance
surface. Every feature has the same shape, and a directory exists only once it has something in it:

```
features/<name>/
├── page.tsx          the route body; detail.tsx for a $id route
├── components/       presentational pieces
├── dialogs/          one file per dialog
├── hooks/            use-*.ts
├── lib/              pure helpers, no React
├── tabs/             a detail page's tab bodies
└── <flow>/           a wizard: dialog.tsx, steps/, its own hooks/ and lib/
```

- A feature's public surface is its `index.ts`: routes, the shell and other features import `@/features/<name>` and
  never a file inside it.
- Features depend one way. `launch`, `plugins` and `offline`/`screenshots` import no feature; `onboarding` uses
  `launch`, `content` uses `onboarding`, `entry` (what a server and an instance both are) uses `content`, `launch` and
  `plugins`, and the pages (`instances`, `servers`, `library`, `settings`, `skins`) sit on top. What two features would
  each need from the other belongs in `components/`, `hooks/` or `lib/`.
- `vite.config.ts` marks `features/` free of import-time side effects, so an `index.ts` import loads only what it names.
  A feature module that registers something when imported would be dropped from the build.
- `app/` is the shell around the routes (sidebar, bars, overlays, notifications). `components/` holds what has no feature:
  `ui/` primitives, `form/`, `layout/` (page, dialog, empty and error states), `controls/` and `display/`.
- Every dialog is an `AppDialog` (`components/layout/dialog`): the parent owns the box, size, header and close button,
  and a dialog supplies a `DialogBody` and a `DialogFooter`. A feature never composes `DialogContent` itself.
- **A dropped file goes through one pipeline** (`lib/file-drop`, shaped like `react-dropzone`): `useDropzone` returns
  `getRootProps()` and `isDragActive`. The drop goes to the innermost accepting zone under the pointer. Bootstrap starts
  the one window-wide drag-drop listener (only it carries a real path, and the daemon takes paths, not bytes) and the
  pipeline hit-tests by hand.
- **Reduced motion is one app-wide rule** (`styles.css`): under `prefers-reduced-motion: reduce` every animation and
  transition collapses to an instant, so the host's own screens and every element a plugin draws honour it without each
  component remembering to.

## Editions in the desktop

The create wizard consumes `editions[]` directly: the provider list, property rules and name field come from the chosen
edition's catalogue, and versions, loaders and create all send the edition. Pages render what the daemon says rather
than testing for Bedrock: ports from `ServerInfo.ports`, content tabs and sources from `accepts` and
`ContentSource.editions`, worlds from `server.worlds` with `.mcworld` import, and a Java row only when `javaMajor` is
present. A flavor's display name is looked up scoped by edition.

## Plugin state

`usePlugins()` (`queries/plugin.ts`) reads `plugin.list`; the `changed` event of the plugin scope refreshes it, and
until it arrives everything is shown. `lib/plugin-owners.ts` is the one table of what each navigation item, route
and slot needs (`/servers` needs `servers`, `/browse` and an entry's content tab need `content`, the settings
`instances` tab and its sync section need `instances`). The tabs filter by it (the sidebar draws from
[the contribution registry](#contributions)), `OwnerGuard` sends a route whose plugin is off back to the library with a
notice, and the library shows a disabled kind as one row with a turn-on action in place of its entries, which are kept,
only hidden. A `plugin_disabled` failure of a background read never toasts.

## Contributions

One registry, `features/plugins/lib/registry.ts`, answers what a view may show of what plugins add. A built-in registers
its sidebar pages in-process with `registerPage` when `app/nav.tsx` loads, before the first render (the
registry is not reactive): `content` registers Browse, `instances` Instances and Screenshots, `servers` Servers. A
plugin's pages, actions and widgets come from the `contributes` field of `plugin.list` (the manifest's
`[[contributes.*]]`, so nothing of the plugin runs). `contributions(plugins, entry?)` (`useContributions(entry?)` over
`usePlugins()`) filters both by the same rules, so it follows enable, disable and scope changes as `plugin.list` does:

- a plugin that is not enabled contributes nothing, and a built-in's registered pages go with the built-in;
- a point bound to a kind (an `entry` page with its `kind`, an action or widget targeting `server` or `instance`) shows
  only beside an entry of that kind, never while that kind's built-in is off, and for a plugin only when its `entries`
  scope holds that entry (no `entries` means none); a `library` action or widget shows only where there is no entry.

The sidebar draws from the registry alone: Library, Skins and Plugins belong to no plugin and stay fixed
(`coreNav`), the registered built-in pages sit between them, and every `nav` page a plugin adds follows, with the
plugin's icon and an accessible name that includes the plugin's name, plus the page's badge from the `plugin.badges`
query (a dot, or a count capped at `99+`; the `changed` scope `badges` refreshes it). It opens
`/plugins/<plugin>/<page>` (`routes/_app/plugins/$plugin/$page.tsx`, `ContributedPage`: a `DetailHero` naming the
plugin with its icon, and the page's body). A `detail` page is a section at the end of the plugin's Overview tab, below
what the host draws from the plugin itself. The plugin manager's own routes are static segments under `/plugins/`, so
`installed`, `catalogue`, `updates` and `repositories` are not valid plugin ids (`kernel::id::is_plugin`, checked
against `routes/_app/plugins/` by a kernel test).

### Mounting

Every point draws a `PluginRoot` (`kind` `page` or `widget`, the contribution's id and, beside an entry, the entry),
which takes a seat on its plugin's frame in the `PluginFrames` pool the app shell holds, and draws what the module sends
for that id through `RemoteRootView`. The pool owns one `Frames` (at most 6 frames, five idle minutes), one `Receiver`
per live frame and one `useWatchdog` per live frame, so a frame nothing is drawn from, a kept-live widget's, is still
pinged.

| Point         | Drawn as                                                                                      |
|---------------|-----------------------------------------------------------------------------------------------|
| `nav` page    | `ContributedPage`                                                                             |
| `entry` page  | a tab on the server or instance, `?tab=plugin:<plugin>/<page>`, after Backups or Logs         |
| `detail` page | a section on the plugin's own page                                                            |
| Action        | an outline button in the library header, or an item in an entry's "more" menu, with its `icon` |
| Widget        | a card on the library or the entry overview (`PluginWidgets`), headed by the plugin's name    |

A plugin that is turned off keeps each of its pages and widgets in place as a host-drawn "turned off" state with Turn
on (`PluginOff`); an uninstalled plugin's are gone, and a selected entry tab of one falls back to Overview
(`useEntryTab`).

- **Widgets start on a click.** The card is a host-drawn placeholder until the user activates it, or until the plugin's
  frame is live for another reason. "Keep live" is a switch on the card kept in `keepLive` of the plugin's UI state
  document (`plugin.ui.set-state`); at launch the pool reads the state of each enabled plugin that contributes a widget
  and `Frames.launch` starts the kept plugins in library order until 6 frames are live. A kept widget the cap left out
  shows a note that the live limit is reached and still starts on a click.
- **The cap.** `Frames.show` never closes a frame with a visible root: it closes the idle frame shown least recently,
  a kept-live one only after every other, and when none can go the root draws "Close a plugin page to open this one".
  A root that drew it asks again whenever a frame closes, comes up or has nothing left in view.
- **An action** with a `command` runs it as a job (the entry's id goes in an argument named after its kind when the
  command declares one); without one, the pool starts the frame (taking an idle frame's slot when full) and the
  receiver asks the module's handler (`Receiver.act`, which waits for the hello). A paused plugin, a refused hello and a
  bundle that did not load fail at once, and one that happens after the click (the pool calls `Receiver.abandon` when
  the frame's bundle fetch fails or its phase becomes `paused`) rejects what is pending; any failure toasts with the
  plugin's name.
- **The plugin list drives the lifecycle.** Each time `plugin.list` changes, a plugin that is no longer enabled (turned
  off or uninstalled) has its kill history forgotten, so turning it on again starts a fresh count, and its frame, if
  any, closed. For an enabled plugin whose `PluginInfo` changed (an update, a grant or entries change) a frame with
  nothing in view that is not kept live is closed; one still in view is asked for its bundle digest, and a changed
  digest swaps the frame for a fresh one (`Frames.replace`) on which each visible root draws again, with a toast saying
  it was updated. The first list only seeds what is compared. Until the daemon applies an update the old bundle keeps
  running under the old grant.
- **Names and icons.** Pages show the plugin in their hero or a mark above them; a `Dialog` or confirmation carries
  the plugin's name and icon in host chrome (`PluginMark`). A manifest action's `icon` and a `Button`'s `icon` go
  through one name-to-glyph map (`lib/icons.ts`); a name Hestia does not know draws nothing, and `iconOnly` draws only
  the glyph with the label as its accessible name.
- **`navigate`.** A module's `navigate(path)` is answered by `mayNavigate` (`lib/navigation.ts`): only the plugin's own
  `/plugins/<id>/<page>`, `/`, `/settings` and `/servers/<id>` or `/instances/<id>` (with a `?tab=`) for an entry in the
  plugin's scope (a `?tab=` naming a plugin tab must name one of the plugin's own entry pages). The manager's routes,
  accounts and other plugins' pages, including their entry tabs, are refused as a thrown `denied`. A `navigate` is
  honoured only while the frame has a visible root and within 5 s of a press the host drew on one of the plugin's
  elements (`Receiver.invoke`), as `Copy` waits for a press; any other is `denied`.

A hook's veto reaches both front-ends as the one error `hook_vetoed`
([its shape](../plugins/README.md#using-a-built-in-package)). Both word it from the error's fields, and the CLI's hint
says which plugin to disable to stop it (`ErrorInfo::hint`).

## The Plugins page

One sidebar item, `/plugins`, that `plugin-owners.ts` never hides, so a disabled built-in can always be turned back on.
It follows the content browser's layout: one header (title, search where a view has one, the view's actions), a row of
section chips under it (`PluginSections`, with counts), and a two-column grid of `ListingCard`s; a card opens a detail
page with a `DetailHero`, tabs, and the readme beside a facts panel (`features/plugins/`, routes in
`routes/_app/plugins/`):

| Route                                | View         | Shows                                                                    |
|--------------------------------------|--------------|--------------------------------------------------------------------------|
| `/plugins`                           | Installed    | Built in, then Installed by you: icon, name, summary, version, a switch |
| `/plugins/installed/$id`             | detail       | Overview, Permissions and Commands tabs (`?tab=`); built-ins only Overview |
| `/plugins/catalogue`                 | Catalogue    | what the added repositories list, with Install by id                     |
| `/plugins/catalogue/$repository/$id` | listing      | a listing's readme, version, repository and author key, with Install    |
| `/plugins/updates`                   | Updates      | the result of a check, with an Update per card                           |
| `/plugins/repositories`              | Repositories | the added repositories, with Add and Remove                              |
| `/plugins/$plugin/$page`             | a page       | a `nav` page a plugin contributes ([above](#contributions))              |

The view is Catalogue, not Browse: `/browse` is the content browser.

**Installed and detail.** The on/off switch is pending, not optimistic: it stays at the daemon's state, disabled, until
the daemon answers and the list refetches, and a refusal shows inline on the card or page. A card is one link to the
detail page, so its switch sits in a `CardAction`, which keeps the switch's click and its portaled cascade confirm from
following the link. The switch reads on for every state but `disabled`, so a failed plugin can be turned off, and its
state badge shows the fault. Pending and the last refusal come from the mutation cache, so a card and the detail page
agree (`hooks/use-plugin-switch.ts`). A disable is sent with `cascade: false`; its `plugin_required` refusal names the
dependents, which a confirm lists before it resends with `cascade: true`. Remove (WASM plugins only) confirms first, and
its `plugin_required` refusal, a plugin that an installed one depends on, shows inline. A plugin with `hasIcon`, built-ins
included, draws its icon from `plugin.icon` as a `data:` URL, any other a placeholder glyph. **Overview** renders the
readme from `plugin.readme` (or `plugin.listing.readme` for a listing) as Markdown with raw HTML off, or the summary
when there is none, beside id, version, source, what it needs and what needs it (each a link) and what it provides.
A WASM plugin adds **Permissions** (from `plugin.grant`, an optional one with a switch over `plugin.permission`, then
**Entries** whenever `plugin.entries` is set, over `plugin.entries`, and **Secrets** only when it holds `secrets`) and
**Commands** only when it declares any. Install by id, in the Catalogue header, opens a repository, id and optional
version form that leads into GrantReview.

**Secrets** are a key and a password field, and are write-only: there is no read channel. `pluginMutations.setSecret` is
a `mutation()` with `gcTime: 0` whose variables hold the value only while the call is in flight; the call site resets it
on settle and clears the field on success and on failure, so the value is in no query key, cache entry or notice. The
daemon's refusal never echoes it, because the bridge logs a failed call's error. **Commands** render a form from each
`CommandSpec`; Run is a job mutation over `plugin.run`, so its progress and cancel live in the job store.

**Developer mode.** A switch in Settings, General sets `plugins.developer` over `config.set`; the plugin views read it
through `configQueries.value('plugins.developer')`. While it is off, Install from directory is hidden; while it is on,
Installed shows it in its header and a notice says a directory is unsigned. It gates nothing else.

**Repositories.** Add takes one field, the link a publisher shares, and shows a preview from `plugin.repo.inspect`
(the id the index names, its URL, its plugin count and the signer's fingerprint) before **Trust and add** sends
`plugin.repo.add` with that fingerprint. A link without `#key=` is marked as trusted on first use, with a notice to
compare the key with the publisher's.

**Catalogue.** Searchable by name, summary and id. Each card shows the listing's icon, name and summary, the newest
version, the repository and an Installed badge with Manage, joined from `plugin.list` by id rather than carried on the
entry, since a field would be stale the moment an install settles. The listing page adds the readme and the author
fingerprint (the key's SHA-256, short form). A listing icon is
`hestia-image:`'s `?r=<repository>&p=<id>` form (`listingIcon` in `lib/remote-image.ts`): the webview never names the
URL, and an installed plugin draws its own package's icon first. A `revoked` entry, a repository in `failed` and one
answered from its stored index (`stale`, only while online) each render as a notice above the list. The listing name is
repository-signed and the package's is author-signed, so GrantReview opened from here warns when they differ.

**The catalogue's own key root.** Browsing fetches every repository's index, and `plugin.release.inspect`,
`plugin.update.inspect` and `plugin.updates` declare `CHANGES: plugins`, so a catalogue under `keys.plugins.all` would
refetch every index each time a review opened or a revocation arrived. It lives under `keys.pluginCatalogue` instead
(`PLUGIN_CATALOGUE`, `queries/core/keys.ts`). `invalidateAll`, which answers `changed{plugins}` and every reconnect, skips
that root beside the footprint walks, and the plugin mutations' `keys.plugins.all` sweep does not reach it. The query
has a `staleTime` of `CATALOG_STALE_MS` (five minutes) and is refetched only by the Refresh button, by a mount of the
view once stale, or by a successful `plugin.repo.add` or `plugin.repo.remove`, which marks it stale so the next mount
refetches. A revocation browse applied reaches the page through the plugin list (the browse handler publishes `changed`)
and the `revoked` notice.

**Updates.** Check runs `plugin.updates`; the query is disabled and fetches only on Check, since the call reaches every
repository and publishes `changed{plugins}` itself. Every update is inspected, then applied with the inspected digest
(`plugin.update` requires it, so there is no apply-at-once path): an update with `widened` false confirms once
(installed to available), and a widened one opens GrantReview in update mode. An applied update leaves the list it was
found in without a new check.

**Offline** (`network.offline`, or no connection): Catalogue and Updates keep what they last showed under an offline
notice, and Refresh, Check, Install and Update are disabled until the network returns; with nothing to keep the view
says it is offline. A repository that cannot be reached lands in `failed`, or in `stale` when a stored index answers. An
installed plugin's icon still draws, since it comes from the package; a listing icon comes from the daemon's image
cache when it was fetched before, else a placeholder.

**GrantReview** (`review/`) is the one approval dialog for an install from a repository (the catalogue or the
by-id form), an install from a directory and a widened update, so the signer line, tier warnings and dependency plan
look the same in each. It takes an `Inspection` and returns a `Choice` (an entries scope in update mode); the caller
(the catalogue row, the by-id and directory flows, an update row) sends the inspection's `approvalDigest` unchanged. It
holds no editable copy of the grant. It shows:

- the signer (repository, an official or author badge, the author's fingerprint in short form with the full value on
  demand), or an Unsigned notice for a directory, and a notice when the signer's fingerprint matches no installed
  repository plugin (derived from `plugin.grant` of each);
- the inspection's `warnings`, then every permission with its prompt and scope values, `unrestricted` ones and `wrapper`
  programs marked and listed first, each optional permission with a checkbox that starts unchecked;
- the entries picker when a required permission, or an optional one that is ticked, takes entries, the schedules, and
  what the plugin needs;
- the dependency `plan`, read-only. `Choice` covers the root plugin only: a member installs with its optional
  permissions declined and an empty entries scope, so it reaches no server or instance until the user changes it.

In **update mode** it shows `UpdateInspection.added` first (what the update asks beyond the approved grant, each new
optional permission marked as starting off) and the rest of the grant below, with no optional checkboxes:
`PluginUpdateApplyParams` takes `entries` and no `Choice`, so a new optional permission arrives declined and is granted
afterwards from Permissions. It returns an entries scope only when `added` has a permission that takes entries. The
front-end never re-derives what widens; the daemon's `added` is the one source.

## Plugin frame isolation

A plugin's UI runs in a sandboxed frame (`allow-scripts`, never `allow-same-origin`) under a CSP of
`default-src 'none'; script-src 'nonce-<n>'; worker-src blob:; connect-src 'none'; frame-src 'none'; form-action 'none';
base-uri 'none'`, so `style-src` and `img-src` fall to `'none'`.
[How the frame is delivered](#frame-delivery-and-lifecycle) follows the isolation findings below.
[Decision 0011](../decisions/0011-frame-isolation-is-proven-in-the-real-webviews.md) proves it in the real webviews:
`crates/desktop/isolation/` drives the binary built with the test-only `isolation` feature through `tauri-driver`, in
its own workflow, `isolation.yml`, which is not part of the release gate. The workflow runs when the sources of any
crate it builds and runs change: `desktop`, `daemon`, `engine`, `minecraft`, `host`, `kernel`, `proto`, `client` and
`common`. It also runs for `packages/ui`, `frontend` and `Cargo.lock`. It attacks the real frame, not a stand-in: the harness points the
daemon the app starts at a throwaway data home, installs a component-less fixture plugin whose module is
`isolation/module.ts` (built with `@hestia/ui`, one self-contained file), and loads
`hestia-plugin://localhost/isolation/<digest>/frame.html`, so the scheme handler, its CSP and nonce, the bootstrap and
the worker are the shipped ones. The `isolation` feature adds only a probe script to the frame document, under the
frame's own nonce, a `?csp=relaxed` switch that widens `connect-src` for one control run, and the `canary` commands.

**What the job gates.** A frame without the invoke key must have an opaque origin, no `__TAURI_INTERNALS__`, no network
(a loopback server counts any hit), no parent access, and no way to run the `canary` command by any path (`ipc:` and
`http://ipc.localhost` fetches, `window.ipc`, `window.webkit.messageHandlers`, `chrome.webview`). The same holds for the
worker the module runs in: its origin, `__TAURI_INTERNALS__`, loopback hits and `ipc:` fetches are probed by the module
and read back from the page it draws. The real worker must start and that module must draw its page through the shipped
bridge. A trusted-page control runs the same attempts with the real key, so "no command ran" cannot be vacuous; a run
with `allow-same-origin` and a run with a relaxed CSP must each be detected as the escape they open. The frame is then
lent the key and tries again; that outcome is recorded in the job summary and the `isolation-<os>-<origin>.json`
artifact, never gated, together with the frame's load time, the time from the start order to the first render (budget
500 ms) and the worker's own JS heap after that first render. The heap is read on WebView2 only: the harness takes the
Edge driver's `debuggerAddress`, finds the worker target in its target list and asks it `Runtime.getHeapUsage`
(`usedSize`). WebKitGTK offers no such endpoint, and any failure along the way (no address, no worker target, no
answer) is recorded as "not measured" with its reason, never as a failure of the job.

**`Frame`.** The fixture also declares a `nav` page whose module draws a `Frame` of `assets/frame.html`, with
`"frame": true`. After the checks above the harness clicks that page's sidebar link in the app, so the real route,
receiver, `Frame` element and iframe are the ones under test, and a message listener the harness installs in the main
page collects what the document posts to its parent. The job gates: the iframe is `sandbox="allow-scripts"` and loads
the package asset from the plugin scheme; the document has an opaque origin, no `__TAURI_INTERNALS__` and no parent
access, and runs no command by any IPC path; a stylesheet of its own directory loads (so the CSP source matches on that
webview); a remote script, style, image or frame, the same four from another path of the scheme, `eval`, `new Function`,
an inline script, a style attribute and `<base>` each raise a violation of the directive that governs them
(`script-src`, `style-src`, `img-src`, `frame-src`, `base-uri`, `connect-src`), `fetch` fails and the loopback server sees
no request; no window opens, no fullscreen is granted and the app is not navigated; and the bar is above the page, the
page is inside the box, and the element hit at the bar's centre is the bar. The page joins the bridge over the real port
with `connect()` (a classic script the harness builds from `@hestia/ui/frame`).

**`hestia-image` from a `Frame`.** The page is handed a `hestia-image` URL that carries the launch token and a `probe=1`
mark, so the CSP is what refuses it, not the token. It tries it as an `<img>`, a stylesheet, a frame, a CSS
`background`, a `fetch`, and as the target of its own navigation (the app page, which does not know the URL, only
relays it): each raises its directive, and each navigation is refused by one of two walls (the main window's
`frame-src`, whose violation the app's document sees, or the shell's navigation guard, which the isolation build counts;
the harness waits for either and prints which, `frame-navigation: refused by csp|shell`). The scheme's request counter for marked requests, which counts a refused
request too, stays at zero together with the loopback canary. Controls: the trusted page draws the same package image
with the token and is refused without it. A unit test fails if `frame-src` in either CSP names anything but
`hestia-plugin`.

**A looping page.** The last step loads a `Frame` page that runs `while (true) {}` after a short delay and gates that
the shell recovers: within 30 s the app answers again, on the same route, the Frame's iframe is gone and the plugin's
paused notice is shown (a webview where the page never freezes the app passes by that observation). On WebKitGTK the
WebDriver session does not survive the terminated web process, so when the page cannot be reached the proof is
independent of it: the app process is alive and the plugin's `ui.json` in the run's home, which only the reloaded page's
recovery writes, says `paused`. The step prints `frame-loop: recovered via webdriver|daemon`. It is bounded; the app is
killed after it, and so is the daemon the run started, whichever way the run ends.

**The welcome.** The run's home is fresh, so the harness seeds the `prefs.json` the welcome dialog writes when
dismissed (and the tours and checklist) before the app starts; no dialog covers what the harness hits or clicks.

**Which hit.** An `elementFromPoint` at the bar's centre is reported with the element it found (tag, classes, nearest
`aria-label` and `data-slot`), after the bar is scrolled to the middle of the viewport so the app's own sticky header
cannot cover it. WebKit throws `EvalError` for `eval` and `new Function` under the CSP without a
`securitypolicyviolation` event, so those two probes are proven by the throw; every other probe needs its directive.

**Why the key is the boundary.** On WebKitGTK wry builds an IPC request from the top-level page's URL, and Tauri treats
every registered custom scheme as local, so a frame's origin never reaches the origin check. Keeping IPC from a frame
rests on the invoke key staying secret: the frame cannot read it (opaque origin, cross-origin to the page). The
`Origin: null` refusal of `ipc:` is Tauri failing to parse `"null"`, not a policy, and `allow-same-origin` on a
registered scheme would mean full IPC. `frame-host` must never hand the key, or anything that carries it, to a frame.

Probes seen in Chromium (the job's probe and module over http with the same header; WebView2 shares the engine). Each
runs in the frame and in its blob worker, and the job lists what threw and which directive was violated per webview:

| Probe                                  | Result                                                             |
|----------------------------------------|--------------------------------------------------------------------|
| `eval`, `new Function` (frame, worker) | refused, `script-src`                                              |
| `import()` of a blob in the worker     | refused, `script-src-elem`: the entry stays one file               |
| `setAttribute('style')`, `<style>`     | refused, `style-src-attr`, `style-src-elem`                        |
| `element.style.x = …` (CSSOM)          | allowed                                                            |
| an `Image` from the loopback server    | refused, `img-src`                                                 |
| a blob worker from an opaque frame     | starts                                                             |

The DOM polyfill needs no directive, seen in Chromium: a blob worker in an opaque frame under the CSP above, running
`@hestia/ui`'s shim (`@remote-dom/core/polyfill` 1.12.1) and `react-dom`, built a tree with an inline style and an
image both by hand and through React. Nothing was violated, no image was requested, and the bundle holds no `eval` or
`new Function`; a control `eval` in the same worker was refused under `script-src`. In the worker the style and the
image are data on a polyfilled node; only the host's components draw them. A polyfill that needs `eval` or
`new Function` would be rejected or patched, never allowed `'unsafe-eval'`. Open: the same table on WebKitGTK and
WebView2 from the job.

### Frame delivery and lifecycle

A srcdoc frame would inherit the app's CSP, which blocks the bootstrap, so the frame's document comes from its own
scheme, `hestia-plugin` (`crates/desktop/src/frame/mod.rs`, modelled on `hestia-image`):
`hestia-plugin://localhost/<plugin>/<digest>/frame.html`, `http://hestia-plugin.localhost/…` on WebView2.

- **The handler** asks the daemon for `plugin.ui.frame { plugin, digest }`. The daemon keeps the bundle digest the
  plugin was loaded with, after the load checked its approval. It reads only the bundle from the store, under the lock
  an update swaps the directory with, and hashes it off the executor. The digest must be the one in the URL and the one
  the plugin was loaded with, so a package altered at rest or replaced by an update since the URL was made gets no
  frame (404, logged). Only an enabled plugin with a UI module has one (`unsupported`: the plugin has no UI module). It
  answers the entry script and nothing else of the package, and the handler serves no other path. The entry is
  `ui/index.js` unless `plugin.toml` names another with `ui_entry` (a `.js` path under `ui/` or `assets/`); a package
  whose bundle lacks it is refused when it is installed. A refusal answers 404 when the daemon said no and 502 when it
  could not be asked, with `default-src 'none'` and `no-store`.
- **The document** holds the entry as base64 of its UTF-8 (`<script type="text/plain">`), so nothing in it can end the
  element or change on the way, followed by the bootstrap (`@hestia/ui`'s `boot.ts`, bundled by
  `crates/desktop/build.rs` with `bun build`), which decodes it, under a per-response nonce. Every response carries the
  CSP above as its own header and `no-store`.
- **The main window** gains `frame-src hestia-plugin: http://hestia-plugin.localhost` in `csp` and `devCsp`; nothing
  else widens. Tauri does not apply `devCsp` to a page served from `devUrl`, so the Vite dev server sends it itself as
  the `Content-Security-Policy` header, read from `tauri.conf.json` (`frontend/build/dev-csp.ts`): without it a `Frame`
  page could navigate itself anywhere in a dev build. A dev build on Linux loads the app from `http://localhost:1420`, which WebKitGTK refuses a custom-scheme
  load from, so `trust_dev_page` adds `hestia-plugin` to the webview's CORS allowlist beside `hestia-image` and `asset`.
- **The digest** is the bundle digest (`Bundle::digest`). A host learns it, with the catalogue for its locale, from
  `plugin.ui.bundle { plugin, locale }`, which answers from what the plugin was loaded with and reads no file. A locale
  that is not a BCP 47 tag is a bad request.

`IframeHost` (`features/plugins/frame/iframe-host.ts`) implements `FrameHost` over a hidden
`<iframe sandbox="allow-scripts">`. When the frame loads it transfers a control port in `init`, then a bridge port with
`start` (carrying the environment: appearance, locale, direction and the catalogue with the plugin's default locale as
fallback); `post` and `onMessage` ride the bridge, and a message posted before the worker starts waits for it. The
host reads no window message at all: the frame is known by the port it holds, never by `event.origin`, which an opaque
origin reports as `null`. A frame's report that its worker crashed is only logged: any uncaught error raises it, so a
hung worker is found by the watchdog's unanswered pings alone. `terminate()` removes the frame, and `start` again loads
a fresh one. The invoke key, or anything carrying it, is never posted to a frame.

A `Frame` (`features/plugins/frame/frame.ts`) is one plugin's `host` and the `Watchdog` that is the only caller of the host's
`start` and `terminate`; `close()` closes the watchdog for good, so nothing brings the frame back. `launchFrame`
(`features/plugins/frame/launch.ts`) is the production factory: it creates the `IframeHost` and its watchdog, fetches
`plugin.ui.bundle`, posts the environment to the host and tells the watchdog the bundle's digest, which is what the
frame starts at. A watchdog started before the bundle answers waits for it; one closed before then never starts.

`Frames` (`features/plugins/frame/frames.ts`) is the lifecycle, over a factory of frames (`launchFrame` is the real one):

- One frame per plugin, created when a root is first shown, removed five minutes after its last root closes, never
  while the plugin is kept live (the caller names those plugins; the choice is the UI state document's).
- At most 6 frames are live. A frame with a visible root is never closed to make room: the idle frame shown least
  recently goes first, a kept-live one only after every other idle frame, and when none can go `show` answers `null`
  and the caller draws the placeholder. `onClose` says which frame closed and why, so a widget whose kept-live frame was
  evicted reverts to its placeholder.
- `start` brings up a root-less frame (a kept-live widget at launch) only into a free slot, so launching in library
  order fills six and leaves the rest as placeholders; an action passes `mayEvict` to take an idle frame's slot.

### Frame: the visible escape hatch

`Frame` ([decision 0018](../decisions/0018-a-frame-page-is-a-package-asset-under-ui-frame.md)) shows an `.html` file of
the plugin's `assets/` for what the element set cannot draw. A bundle asks for it with `"frame": true` in
`ui/hestia.json`, which derives `ui:frame` (the flag is a source of the derivation beside the imported interfaces);
`assemble` refuses a package whose `assets/` holds a page without `frame`, or `frame` without a page, and any `assets/`
member whose name the scheme could not serve (each segment is letters, digits, `_`, `-` and `.`, and does not start
with `.`). The Vite plugin writes `frame` when the built module keeps `Frame` and `assets/` holds an `.html` file, and
builds each page's script: a `<script src="./chart.js">` of a page whose source sits beside it (`chart.tsx`) becomes one
classic script of that name (no module, no chunks), and what it imports of the API and `fetch` is listed in
`interfaces`. `plugin.ui.bundle` answers `frame` (the plugin holds `ui:frame`) and `pages` (the `.html` files of
`assets/`), so a `Frame` of a plugin without the permission, or of a page the package lacks, draws a notice of the host
and no iframe.

- **The element** (`receiver/elements/overlay.tsx`) draws a bar of host chrome with the plugin's name and icon, then the
  page in an `<iframe sandbox="allow-scripts">`: never `allow-same-origin`, `allow-forms`, `allow-popups` or
  `allow-top-navigation`. The bar and the iframe are siblings in a box that clips, so the page cannot paint over the
  bar. `src` is the bundle path of a page (`assets/<plain segments>.html`, no query); anything else draws a notice and
  no iframe. The page's URL names the digest the plugin's frame was started at, which `RemoteRootView` takes as `page`
  (the plugin id and `frame.watchdog.digest`).
- **The files** come from the `hestia-plugin` scheme at `/<plugin>/<digest>/assets/<path>`. The handler asks the daemon
  for `plugin.ui.asset { plugin, digest, path }`, which re-derives the approved digest as for the frame document and
  answers a member under `assets/` as base64, only for a plugin holding `ui:frame` (checked before anything is read:
  `unsupported`, `plugin_has_no_frame` otherwise, 404 here). The read is the one an image's asset takes, through the same
  UI slot of the plugin, so a page cannot make the daemon read the package without limit: the wait is bounded and a
  plugin with no slot free answers `plugin_busy`, which the scheme turns into 503. A refusal is logged at `debug`, since
  a page can navigate itself to a bad URL without limit. Only `.html`, `.js`, `.css`, `.png`, `.jpg`, `.jpeg`, `.gif`,
  `.webp` and `.svg` are served, with `nosniff` and `private, max-age=31536000, immutable` (the digest in the URL names
  the bytes); an SVG carries `script-src 'none'` alone. Every other response carries `default-src 'none'; script-src <own>; style-src <own>; img-src <own> data:; connect-src 'none';
  frame-src 'none'; form-action 'none'; base-uri 'none'`, where `<own>` is
  `<scheme>://<host>/<plugin>/<digest>/assets/` as the webview addressed it: scripts, styles and images load from the
  signed package and nowhere else, never inline, and no other plugin's directory or path of its own matches.
- **The bridge** (`features/plugins/frame/document.ts`). When the iframe has loaded, `joinPage` transfers one port in `init`
  to the document the iframe holds at that first `load`, and answers over it with the same `Bridge` as a module's, as
  the plugin and nobody else (`request` has no view, so no entry; the daemon's limits per plugin apply to both). The
  page's first message must be a hello that passes the gate a module's does, and a page built for another version of
  the UI package is refused with the module's message and answered nothing. Only a navigation after that first `load`
  is cut off: the new document is never handed the port, and the old bridge's daemon subscriptions end at once. The host
  reads no window message. `navigate` is refused: the host cannot see a press inside the page. `@hestia/ui/frame` is the
  page's side: `connect()` takes the port from the first `init` sent by the embedding window, then `request`, `run`,
  `fetch` and the generated API modules work as in a module.
- **Leaving.** The iframe goes, and its bridge with its subscriptions, when the route is left, when the plugin is
  paused or its module fails (the receiver closes its views) and when it is disabled (the receiver closes).
- **A page that never yields.** There is no worker to terminate, and on WebKitGTK the sandboxed iframe runs in the app's
  own web process, so `while (true) {}` freezes the whole app (measured by the isolation job). The shell watches for it
  (`frame/watchdog.rs`). While a page of a plugin is shown, the app page tells the shell which plugins (`frame_shown`, from
  `features/plugins/frame/hang.ts`, held by the `Frame` element) and sends `frame_beat` once a second; a frozen page cannot.
  A timer in the shell finds a silence of 5 s while a page is shown and restarts the web content (`webview/restart.rs`: on
  Linux it terminates the web process, since a reload is a message that process would have to answer, and reloads when
  the view reports it gone; elsewhere the main webview reloads), on the same route. The reloaded page asks `frame_hung`
  once, before it draws, counts a kill in the plugin's `KillHistory` and pauses the plugin through
  `plugin.ui.set-state`, which draws the paused notice with Resume. No beat is expected while no page is shown, nor
  while the document is hidden (`frame_visible`; the webview throttles a hidden page's timers): the watch resumes, with
  5 s of grace, when the page is visible again or the window gains focus, so a page that froze while hidden is still
  found. A gap between two of the shell's own ticks longer than 5 s (a suspend) restarts the silence instead of counting
  it. The `ui:frame` prompt says a page that stops responding is closed and paused.

The isolation job covers a `Frame` page through the real route (see [Plugin frame isolation](#plugin-frame-isolation)).

## The UI package

`packages/ui` is `@hestia/ui` (`MIT OR Apache-2.0`, its own `bun.lock`, the `ui` job in `ci.yml`; it moves with the SDK
to the plugin SDK repository). A plugin module and the desktop import the same definitions, so the allowlist cannot
drift from the author's types. [Decision 0013](../decisions/0013-plugin-ui-is-remote-rendering.md) is the model and
[0014](../decisions/0014-the-module-runs-in-a-worker-in-a-frame.md) the frame.

| Entry                  | For            | Holds                                                                         |
|------------------------|----------------|-------------------------------------------------------------------------------|
| `@hestia/ui`           | the module     | `definePlugin`, the elements as components, `t`, `useContext`, `HestiaError`  |
| `@hestia/ui/host`      | the desktop    | allowlist and schemas, hello gate, worker link, protocol types                |
| `@hestia/ui/bootstrap` | the frame      | `bootstrap`; `src/frame/boot.ts`, which the desktop's `build.rs` bundles      |
| `@hestia/ui/frame`     | a `Frame` page | `connect`, then `request`, `run`, `fetch` and the generated `api/*` modules   |
| `@hestia/ui/wire`      | both           | the wire codec and client generator ([0012])                                  |

[0012]: ../decisions/0012-wire-json-from-the-wit-table.md

`src/` is laid out by who runs the code: `host/` (the desktop), `frame/` (the frame bootstrap and a `Frame` page),
`module/` (the plugin's own module, behind `index.ts`), `tools/` (the Vite plugin and the mock host an author runs),
`shared/` (what more than one of them reads: protocol, versions, hello, element definitions), beside `api/` and `wire/`.

**Elements.** `src/shared/definitions.ts` names each element, its properties as schemas (`src/shared/schema.ts`: accessible names are
`name()`, a non-empty string) and its events. The React props type is inferred from it, so a tree missing `alt`, `label`
or `title` fails `tsc` and `checkElement` alike. Properties are plain data and an event carries one detail object, never
a function. `src/module/elements.tsx` registers a Remote DOM element per definition and wraps it in a React component;
the bindings are our own, not `@remote-dom/react@1.2.3`, which peers React 17 and 18. React 19 sets properties on custom
elements itself but derives an event name from `onRowAction` and routes known names (`onChange`, `onInput`, `onSelect`)
through its delegated events, so the wrapper strips the handlers and attaches them to the element itself.

**The worker.** `definePlugin` registers the module and, inside a worker, waits for the bootstrap's `start`, which
transfers the bridge port; `src/module/runtime.tsx` then sends the hello (`{ ui, packages }`, the versions table), renders each
`render` order into a Remote DOM root with `react-dom`, and relays calls, subscriptions and listener invocations over
the port. The polyfill (`@remote-dom/core/polyfill`, pinned `1.12.1`) is loaded first by `src/module/shim.ts`, which also
defines `Element.prototype.style`, which `react-dom` reads when it loads, and `HTMLIFrameElement`, which it reads when
it commits; the polyfill defines neither.

**The typed API.** `@hestia/ui/api/<package>/<interface>` is generated by `scripts/gen-wire.sh` from the daemon's UI
table (`crates/host/src/wire/ui.json`, [0016](../decisions/0016-a-ui-module-calls-what-the-package-tables-leave-to-it.md)):
one async function per WIT function, an `on<Name>` per topic that returns its `Unsubscribe`, no hook and nothing
WASM-only, and the types an interface uses re-exported beside it. Each module records the package version it was built
against when it loads, and the hello lists those beside `hestia:kernel`. `request(name, args)` asks the plugin's own
WASM about no entry and `run(command, args)` runs one of its commands. In a view, `useRequest()` returns `request`
bound to that view: the worker sends the view's root and the host maps it to the entry of the view it drew for that
root (an undrawn root answers `invalid`); nothing in a message can name an entry. `fetch(url, init)` is the web API
over `plugin.ui.fetch`
([0017](../decisions/0017-a-ui-modules-fetch-runs-in-the-daemon-under-the-wasm-network-policy.md)):
a `Request` built from its arguments goes to the daemon as method, URL, header pairs and base64 body, an answer of any
status resolves as a `Response`, and the module follows a redirect itself.

**The bridge.** `features/plugins/frame/bridge.ts` answers a frame's module for the daemon once its hello is accepted. The
plugin is the frame's own and a request's entry is the one of the view the host drew for the root it names, whatever
else a message names. A call or request answers on the frame's port, a refusal as the `plugin-error` the module throws
(a plugin that is off as `denied`, a command of a plugin with no component as `unsupported`) and anything else as
`failed`. A call waits as long as its function's `timeout` in the generated table, plus a margin. A subscription is
opened with
`plugin.ui.subscribe`; each `plugin.ui.event` is routed by its subscription id to the frame's port, and an
unsubscribe, or the receiver closing, ends the daemon's subscription. When the daemon connection comes back the live
subscriptions are opened again under new ids. When the watchdog replaces a worker, the receiver ends every
subscription, drops the replies the old worker was owed and waits for the new worker's hello before it answers
anything. The host's hello is built from
`plugin.ui.packages`, the daemon's tables and not what the module loaded. The `Receiver` owns the bridge, and the
`PluginFrames` pool creates one per frame ([Mounting](#mounting)).

**The frame.** The host sends `init` once through the window (accepted only from `window.parent`), transferring a
control port; `start` (with a fresh bridge port) and `terminate` travel on it, so a looping worker is killed from the
frame's own thread and a restart is another `start`. The worker answers `ping` with `pong` on the bridge; the policy
that reads the silence is the host's.

**Calls and events.** A listener crosses as an id in the record that would carry the function, minted per element and
event and released with the element; the host turns it back into a function that posts `fn`. A call or a subscription
answers with a `reply` or an `event`; a failure reaches the module only as a `plugin-error` case (`HestiaError`), never
as the host's own error text. `connectWorker` treats the worker as untrusted: a message that is not exactly one the
protocol defines, a tree deeper than 64 levels, a `mutate` or `failed` before an accepted hello or for a root it did not
render, a `done` for an action it did not issue and a second `hello` are dropped. The hello is judged by `gateWorker`,
the one gate the desktop's receiver uses too.

**The receiver.** The desktop reads `@hestia/ui` from source (`@hestia/ui/*` is an alias in `vite.config.ts` and a path
in `tsconfig.json`, and `@remote-dom/core` is resolved from the desktop's own install), so a front-end build needs no
second `bun install`. Everything the desktop does with a frame goes through `FrameHost`
(`features/plugins/frame/frame-host.ts`: `start(plugin, digest)`, `post`, `terminate`, `onMessage`), whose
messages arrive unparsed. `features/plugins/receiver/` holds the rest:

- `Receiver` parses what the frame sends and keeps one `Tree` per root behind `gateWorker`: a module that is refused,
  or has not greeted, draws nothing. The refusal reason is logged, never shown.
- `Tree` mirrors a root from Remote DOM records and is the only place a plugin's data is judged. An element, event or
  property off the allowlist is dropped, an attribute never crosses, and a property failing its schema is dropped; an
  element still missing a required property (a name) is not drawn. Dropped nodes keep their place so the plugin's
  indices stay true. At most 5 000 nodes per root and 256 KiB per batch, measured by walking the values (one JSON cannot
  carry, or that refers to itself, is a breach): a breach, or a module's own failure, unmounts that root alone, shows
  a host-drawn notice (an `alert`) and tells the frame to unmount it.
- `receiver/elements/` draws each element with the desktop's own components from the same definitions as the author's
  types. A `Dialog` and a confirmation name the plugin in host chrome, a plugin that ignores `close` cannot hold the
  window (Escape dismisses it locally), and `Copy` writes the clipboard only from a press on its own button.
  `Image` draws through the image proxy ([below](#plugin-images)) and `Frame` shows a page of the plugin
  ([below](#frame-the-visible-escape-hatch)). A field keeps what the user typed while the plugin echoes older input,
  and `Empty` is a `status`.
- `RemoteRootView` keeps React keys on node ids, so focus survives an update, and hands focus to the nearest ancestor
  still drawn when its node is removed or stops being drawn.

`frontend/tests/support/frame.ts` is the scripted `FrameHost` the tests drive.

### Plugin images

An `Image` is drawn by the host as an `<img>` through the `hestia-image` scheme in its plugin mode: `p=<plugin>` with
`u=<url>`, or with `a=<assets/ path>` and `d=<bundle digest>`. The receiver builds that URL itself, from the id of the
plugin whose frame drew the tree and the digest its frame host started at, and only for an `https://` URL or a path
under `assets/`; any other `src`, including one that already names the scheme, draws the placeholder, as does an image
the daemon refuses. The plugin's own code cannot ask for one. Its module runs in the blob worker, where `connect-src` is
`'none'` and a `fetch` of the scheme is refused; the frame document has no `img-src` of its own, so it falls to
`default-src 'none'` and an `Image` there is refused; a `Frame` document's `img-src` is its own `assets/` directory plus
`data:`, and its navigations are held by the main window's `frame-src`, which lists `hestia-plugin` alone, and by the
shell's navigation guard (`frame/navigation.rs`, a plugin hook on the main webview): every navigation it decides, in any
frame, may go only to the app's origin (`devUrl` in a dev build), the plugin scheme and `about:blank`, and anything else
is refused with a `debug` log. Both walls are there because on WebKitGTK the dev page's CSP alone did not hold: a page
navigated itself to `hestia-image:` and to a loopback URL with no violation. The sign-in window is another webview and
is not held to it. A second wall for images does not depend on those: the desktop draws a random token at launch (`token.rs`, from the OS, never logged), hands it
only to the app page (`image_token`, read once at boot by `lib/remote-image.ts`), and the scheme answers 403, with no
daemon call, to a request that lacks it as `t=`. Every URL of the scheme the app builds (`remoteImage`, `pluginImage`,
`listingIcon`) carries it. `crates/desktop/isolation/` attempts all of it in the real webviews, with the token in the
attempted URLs.

The daemon (`image.fetch` with `plugin` and `url`, or `asset` and `digest`, and no `repository` or `source`) holds a
`url` to that plugin's granted `network:connect` hosts under the rules every remote image has: https, a host name, no
credentials, redirects vetted on every hop, 10 MiB, sniffed as an image. The image is only decoded, never run, so a
granted host needs no `unhashed` entry, and it is neither read from nor kept in the shared image cache, so a plugin
cannot evict other entries. An `asset` is read from the stored package once it hashes to the approved bundle digest that
the request names, only under `assets/` and only a path the package lists (checked before the bundle is read), and must
sniff as an image. Either takes one of the plugin's UI slots, from the same in-flight and per-second limits as
`plugin.ui.fetch` but by queueing: where `plugin.ui.fetch` and `plugin.ui.call` are refused at once, an image waits for
its slot and rate token (no lock held), so a page of images draws them all. The wait is bounded by a third of
`image.fetch`'s timeout, which leaves the fetch its own time; only a request that times out waiting answers
`plugin_busy`, and the receiver draws the placeholder. A plugin that is disabled or updated while an image waits ends
the wait (`plugin_disabled`, `plugin_changed`) and gives its place back. A plugin that is disabled or has no UI gets no
image. A package file's URL names its bundle digest, so it is served `immutable` with a year's max-age; a remote image
is served with the day's max-age every remote image has.

**The watchdog.** `Watchdog` (`features/plugins/frame/watchdog.ts`) is the host's policy over a `FrameHost`: it pings each
second and, when a ping has gone unanswered for 5 s, terminates the worker. A `pong` only counts after the worker's
`hello`, so a stale worker's queued answers are not credited to a fresh one. The first kill of a streak starts one fresh
worker by itself and shows "not responding" with Restart until it answers; a second kill leaves the choice to the user.
Three kills in ten minutes, counted per plugin bundle (plugin and digest) by a `KillHistory` that outlives the frame,
pause the plugin's UI; if the daemon refuses to store the pause, the watchdog stops and the failure is toasted.
`useWatchdog` takes the frame's watchdog and runs it over the daemon's UI state: while `plugin.ui.state` says `paused` no
worker starts, and Resume (here, through `WorkerNotice`, and on the plugin's page) writes `paused: false`, which starts
one. Every worker the watchdog starts (the first, a retry, Restart, Resume, or the first once the bundle's digest is
bound) calls `onFresh`, where the receiver's `remount()` has the new worker draw each mounted root again, since what was
posted before the worker started is dropped; it also forgets what the previous worker was told (its hello, its pending
calls and its refusal).

## Notifications and saves

Every piece of feedback has one surface and one owner:

| Surface           | For                                                                          |
|-------------------|------------------------------------------------------------------------------|
| Toast             | an outcome that arrives off-screen or in the background                      |
| Inline            | feedback on the control in view, such as a routine "saved"                   |
| Notification list | every notice of the session, and anything to come back to                    |
| `WarningNotice`   | a degraded state that is still true                                          |
| Plugin surface    | a plugin's notice (toast), question or link (dialog), titled with its name   |

Toasts go through `lib/notify.ts`, the only module allowed to import `sonner` (a lint rule enforces it): bottom-right, at
most three, success and info and warning expire while an error or any toast with an action stays. Each is also recorded
in the notification list under its id. A finished operation is one toast (`notify.outcome` folds warnings and failed
items into the description). The job store reports a job's outcome and a call site never toasts a failure; a cancel says
nothing; jobs another client started, jobs interrupted by a restart and outcomes a dialog already showed are recorded
quietly.

The **bell** in the status bar opens the notification panel: running jobs first (title, stage, percent, Cancel), then
the session's notices newest first. The job store mirrors the daemon's registry (`job.list`, then `job` events carrying
each job's subject), so CLI-started and pre-reload jobs appear. **Inline saves** use `useSaveState` and `SaveButton`: a
spinner only if the write outlasts a short delay, a check for two seconds after. The **launch readout** replaces the Play
button during a launch (stage, percent, bytes, rate, ETA from the job's overall totals, Cancel), appears only once a
launch outlasts a short threshold and is pinned on every route while it downloads.

## Two kinds of offline

A lost **daemon** covers the window (`OfflineOverlay`), since nothing works without it. A lost **connection** blocks
nothing: instances launch, servers run, installed content is there. It gets its own light in the status bar, seeded from
`net.status` and kept live by `net.state` (`queries/net.ts`), and each surface that needs upstream says so itself:

| Surface                                             | Offline treatment                                             |
|-----------------------------------------------------|---------------------------------------------------------------|
| Content browse, project detail, install and version dialogs | `OfflineState` for the whole surface                  |
| Skin library                                        | `OfflineState` when nothing is cached                         |
| Version pickers in the create wizard                | `StaleNotice`: answered from the cached catalogue             |
| Java runtimes, update checks, sign-in               | `OfflineNotice` and a disabled action                         |
| Plugin Catalogue and Updates                        | `StaleNotice` on kept data, else `OfflineState`; buttons off  |
| `/offline`                                          | the dedicated page: which state, what still works, a retry    |

The `offline` code is silenced in the query toast path (the status bar already reports it) but not for mutations: a
mutation is something the user asked for, so being offline is an answer they are owed.

## Browser dev: the fixture daemon

`frontend/src/mock/` fakes `window.__TAURI_INTERNALS__` so the UI runs under plain `vite dev` with no shell or daemon. It
is installed from `main.tsx` only in a dev build and only when the real shell is absent. It mirrors what it replaces:
`state/` (the engine's mutable world), `channels/` (one registrar per domain), `commands/` (the shell's commands),
`router.ts`, `job.ts` and `bus.ts`.

It is **stateful**, because a canned response cannot do the two things that matter: a create must appear in the list it
was made from, and a job must settle (`runJob` blocks until a terminal event). Jobs walk their phases on a timer; a
started entry registers a process and broadcasts `process.*` events. Fixtures are typed against the generated channel
table, so a wire change fails typecheck. An unlisted channel fails a test and, in browser dev, answers with an empty
proxy value and a warning.

## Messages

The catalogue (paraglide/inlang, `frontend/messages/`) is organised on **one axis, where the string is rendered**, one
file per root:

| Root                    | Holds                                                                                               |
|-------------------------|-----------------------------------------------------------------------------------------------------|
| `app.*`                 | shell chrome and shared vocabulary: nav, window, action, label, status, toast, search, time, jobs, validation, daemon |
| `<feature>.*`           | one root per product area (`entry` is shared by servers and instances, launching is `instance.launch`) |
| `domain.*`              | vocabulary mirroring a `proto` enum: content kinds, flavors, gamemodes, provision phases, entry types |
| `error.*` / `warning.*` | the daemon's vocabulary, keyed by variant, looked up dynamically                                    |

Nest with objects, not underscores: paraglide flattens dotted keys to underscores. `frontend/tests/unit/messages.test.ts`
enforces that every locale covers the base exactly with the same placeholders, every referenced key exists and every
defined key has a call site. Dynamically reached tables must be declared in `DYNAMIC_PREFIXES`.

---

# Tray

A resident helper wearing the desktop app's icon. It publishes a `org.kde.StatusNotifierItem` over D-Bus on Linux (the
`ksni` crate) and uses Tauri's native tray crates on Windows. The menu: **Open Hestia**, a status header (version and
running or stopped), a start or restart action, a start-at-login toggle bound to the `autostart` key, and a quit that
stops the daemon while leaving workloads running. A worker thread polls the daemon every two seconds through the client
SDK and reports changes through a `Sink`, so the loop is platform-agnostic; menu actions return over an mpsc channel so
nothing rendering the icon blocks on the socket. Left-click launches the desktop shell. The menu has no per-kind actions
yet, so a disabled `servers` or `instances` plugin changes nothing in it.

A session with no tray host yet is not a failure: the item stays published and registers when a watcher appears.
Single-instance is enforced in each front-end (the tray by an exclusive lock keyed by endpoint, so a dev daemon's tray
and the session's coexist; the desktop by `tauri-plugin-single-instance`).
