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
dispatch. The user reference is [cli.md](../cli.md).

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

Everything else in `commands/` is there because only the shell process can do it:

| Command                                  | Why it is not generic                                                                         |
|------------------------------------------|-----------------------------------------------------------------------------------------------|
| `account_login_sisu` (`auth.rs`)         | Microsoft sign-in completes by reading a native webview window's redirect URL                 |
| `prefs_list\|set\|remove` (`prefs.rs`)   | UI state in `<data_home>/prefs.json`, never crossing the socket                               |
| `icons_allow`, `screenshots_allow`       | widen the asset protocol's scope to entry icons and an instance's screenshots folder          |
| `crash_report`, `log_write`              | a webview error kills the UI without touching the Rust stack                                  |
| `open_path`, `open_url` (`opener.rs`)    | the host's default handler must start with the host's environment (AppImage)                  |
| `hestia-image` scheme (`proxy.rs`)       | an asynchronous URI scheme serving `image.fetch` bytes, `u=<url>` and an optional `s=<source>` |
| `pending_archive`                         | hands the webview the `.hestia` archive the app was opened with                               |
| `ready` (`splash.rs`)                    | the webview reports it has painted, which reveals the window                                  |
| `start_daemon`, `relaunch_daemon`        | the `Client::start()` spawn path behind the offline overlay and after a restart or home move  |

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
module per domain mirrors the client facades. The browser mock's handlers and `queries/invalidation.ts` are typed
against the same tables, so a renamed channel or drifted fixture fails typecheck.

**`queries/`**: one module per domain, for channels a screen uses. Each exports **factories** (options objects, not
hooks: `serverQueries.detail(id)`, `serverMutations.start(id)`) passed to TanStack's `useQuery` and `useMutation`, so one
definition serves a component, a route loader and an imperative fetch. A named hook exists only where a factory cannot
express it (a read composing two sources, or one accumulating live events).

- Keys come from one hierarchical factory, always by **stable entry id**, with sub-resources nested under `detail(id)`.
- Long operations are **job mutations** through a global job store, so an activity surface sees every in-flight job,
  surviving unmount and navigation. The store alone reports a job's outcome.
- Freshness: mutations invalidate their own key prefixes on settle, and `queries/invalidation.ts` maps daemon topics (a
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

- A directory is reached through its `index.ts`; imports from outside name the directory, never a file inside.
- Every dialog is an `AppDialog` (`components/dialog`): the parent owns the box, size, header and close button, and a
  dialog supplies a `DialogBody` and a `DialogFooter`. A feature never composes `DialogContent` itself.
- Vocabulary two features share lives in `features/shared/`, a leaf that may not import a feature. `shared/entry` is what
  a server and an instance both are; `shared/content` is the content vocabulary. Everything else is one-directional
  (`library` to `instances`, `instances` and `servers` to `content`), so the feature graph is acyclic.
- **A dropped file goes through one pipeline** (`lib/file-drop`, shaped like `react-dropzone`): `useDropzone` returns
  `getRootProps()` and `isDragActive`. The drop goes to the innermost accepting zone under the pointer. Bootstrap starts
  the one window-wide drag-drop listener (only it carries a real path, and the daemon takes paths, not bytes) and the
  pipeline hit-tests by hand.

## Editions in the desktop

The create wizard consumes `editions[]` directly: the provider list, property rules and name field come from the chosen
edition's catalogue, and versions, loaders and create all send the edition. Pages render what the daemon says rather
than testing for Bedrock: ports from `ServerInfo.ports`, content tabs and sources from `accepts` and
`ContentSource.editions`, worlds from `server.worlds` with `.mcworld` import, and a Java row only when `javaMajor` is
present. A flavor's display name is looked up scoped by edition.

## Plugin state

`usePlugins()` (`queries/plugin.ts`) reads `plugin.list`; the `changed` event of the plugin scope refreshes it, and
until it arrives everything is shown. `features/plugins/owners.ts` is the one table of what each navigation item, route
and slot needs (`/servers` needs `servers`, `/browse` and an entry's content tab need `content`, the settings
`instances` tab and its sync section need `instances`). The sidebar and the tabs filter by it, `OwnerGuard` sends a
route whose plugin is off back to the library with a notice, and the library shows a disabled kind as one row with a
turn-on action in place of its entries, which are kept, only hidden. A `plugin_disabled` failure of a background read
never toasts.

The Plugins page (`/plugins`, one sidebar item that `owners.ts` never hides, so a disabled built-in can always be turned
back on) lists every plugin, built-ins first, and `/plugins/installed/$id` is its detail page. The on/off switch is
pending, not optimistic: it stays at the daemon's state, disabled, until the daemon answers and the list refetches, and
a refusal shows inline on the row or page. The switch reads on for every state but `disabled`, so a failed plugin can be
turned off, and its state badge shows the fault. Pending and the last refusal come from the mutation cache, so a row and
the detail page agree (`features/plugins/hooks/use-plugin-switch.ts`). A disable is sent with `cascade: false`; its
`plugin_required` refusal names the dependents, which a confirm lists before it resends with `cascade: true`. Remove
(WASM plugins only) confirms first, and its `plugin_required` refusal, a plugin that an installed one depends on, shows
inline.

A hook's veto reaches both front-ends as the one error `hook_vetoed`
([its shape](../plugins/README.md#using-a-built-in-package)). Both word it from the error's fields, and the CLI's hint
says which plugin to disable to stop it (`ErrorInfo::hint`).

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
| `<feature>.*`           | one root per `frontend/src/features/` directory                                                     |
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
