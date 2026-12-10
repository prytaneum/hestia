# The daemon

*[← Architecture](../architecture.md)*

`hestiad` is the resident core. It owns the IPC endpoint, routes requests to handlers, runs background loops and manages
login autostart. It is the only crate that links the [engine](engine.md), which makes the front-end boundary a
compile-time fact.

```mermaid
flowchart LR
    MAIN["main.rs<br/>clap, logging"] --> REC["recover()"] --> BIND["bind endpoint"] --> ACC["accept + authorize peer"]
    ACC --> CONN["connection<br/>id + outbound mpsc"] --> ROUTER["router"]
    SVC["services/<br/>one registrar per domain"] -.->|"handle::&lt;C&gt;"| ROUTER
    ROUTER --> ENG["engine"]
    MGRS["job managers"] --> ENG
    MGRS --> HUB["event hub"] --> CONN
    BIND --> TRAY["tray (detached)"]
```

## Bootstrap and the serve loop

- **`main.rs`** is bootstrap only: clap (`serve`, the default, plus `ping` and `stop`), logging, dispatch. `hestiad
  stop` is a graceful self-stop that leaves supervised processes running, so the Windows installer can quiesce the
  daemon without the CLI.
- **`server.rs`** binds the endpoint ([`client::transport`](wire.md#clienttransport-transport-and-envelope)) and
  accepts connections, rejecting any peer that is not `authorized()`. Each
  connection gets an id and an outbound mpsc channel drained by a writer task, so a streaming channel such as
  `events.subscribe` is an ordinary handler that pushes onto it. The loop runs under `tokio::select!` against
  `daemon.stop` and an OS signal.
- Once listening it spawns the tray, best-effort and detached; skipped on a headless session or with `HESTIA_NO_TRAY=1`.

## Layout

| Folder       | Holds                                                                                                  |
|--------------|--------------------------------------------------------------------------------------------------------|
| `router/`    | channel routing, the registrar (`channels.rs`), the request context, the plugin's way in (`calls.rs`) and what a request changed |
| `runtime/`   | the long-lived collaborators: `Runtime`, claims, cancellations, the event hub, the plugin surface, entry resolution and views, entry processes |
| `jobs/`      | the job runner and one file per job family                                                             |
| `watchers/`  | the background work the daemon starts on its own                                                       |
| `services/`  | one registrar per domain                                                                               |
| `autostart/` | login service registration                                                                             |

## runtime/

`Runtime` holds the `Engine`, the plugin registry, the `EventHub`, the job runner and the stop `Notify`. A handler
receives a `HandlerContext { runtime, conn_id, out }`: collaborators through `ctx.runtime.*()` and the outbound channel
for streaming.

## router/

`Router` maps a channel to a handler; an unknown channel is a well-formed error. `Channels` is the registrar:
`on.handle::<C>(...)` decodes `C::Params` (a bad payload answers `bad_request`), runs the handler and encodes
`C::Result`, mapping an `ErrorInfo` to its code. Because names and shapes come from the contract, a handler cannot
drift from the client.

The router also enforces the account gate: the whole `instance.*` surface (and the instance-only `sync.*`) answers
`unauthorized` until an account exists. A verb both kinds share is one channel per kind (`server.content.add`,
`instance.content.add`, `instance.stop`) over one handler, so the prefix gates it too. `Channels::twins` registers the
pair and sets `target.kind` from the channel before the payload decodes: an absent kind takes the channel's, a different
one is refused `bad_request`, and a plugin's call is checked for the same before its entry scope is. The catalogue calls
(`entry.flavors|versions|loaders`) take the kind in the payload, belong to no plugin and need no account: they read the
catalogue and touch no entry.

The router also gates by owner: it takes an admission for the contract's `OWNERS` from the runtime's plugin registry and
answers `plugin_disabled` naming the first owner that is not enabled. Only the router builds a `HandlerContext`, so a
handler always holds the admission, and it starts jobs through `ctx.jobs()`, whose `start_*` carry it into the job, so
the owners count as running until the job settles. Work the daemon starts on its own (a scheduled task, an
auto-update, a plugin's `jobs.start`) takes `Runtime::admitted::<C>()` or `Plugins::admit(C::OWNERS)` for the contract
it corresponds to and skips when refused. The kernel's own channels have no owner.

## jobs/

One value, `Jobs`, and a file per family: Java install, server create and update, instance launch, backup, content,
modpack, transfer, plugin command. Each answers at once with a job id, runs blocking engine work off-thread and
publishes `JobEvent`s through the hub.

A `start_*` function builds a `Spec` (id, prefix, the claim it holds) and hands `Admitted::run::<C>` a closure taking
the engine and a `Reporter` and returning `C::Done`. The runner (`job.rs`, with `progress.rs` coalescing) owns spawning,
cancellation, terminal classification, event construction, logging and the `JobInfo` registry behind `job.list`. A
family serving several contracts takes `C` as a type parameter, so the event names the contract that started it.

```mermaid
sequenceDiagram
    participant C as client
    participant H as handler
    participant M as Jobs
    participant E as engine
    C->>H: server.update
    H->>H: claim "server-<id>"
    H->>M: start_server_update(..., claim)
    H-->>C: JobStarted { id }
    M->>E: engine.update_server(spec, job)
    E--)C: job: progress (via the hub)
    E-->>M: Ok | Err
    M--)C: job: done | failed | cancelled
    M->>M: claim released on drop
```

**Claims.** `runtime/claims.rs` holds `Claims`: one map from an entry key (`server-<id>`, `instance-<id>`) to the
`JobKind` holding it. `claim()` returns a guard released on drop, or the holder's kind, which the guards turn into the
typed busy error. A handler takes the claim in `guards` and moves it into the job it starts, so check and claim are one
step. The scheduler takes the same claim before a scheduled task or backup.

`Jobs` hands a prepared launch plan to the supervisor under a deterministic process id (`server-<id>`,
`instance-<id>_<seq>`), so any channel can find an entry's process without bookkeeping.

## watchers/

| File              | Cadence      | Does                                                                                             |
|-------------------|--------------|--------------------------------------------------------------------------------------------------|
| `scheduler.rs`    | every minute | runs each running server's due scheduled tasks (restart, console command, backup)                |
| `schedules.rs`    | every minute | runs the plugins' due schedules                                                                  |
| `metrics.rs`      | every 2 s    | samples CPU and memory of supervised processes, CPU normalised by logical cores                  |
| `network.rs`      | ticking      | confirms a stale reachability state and pushes every transition to subscribers                   |
| `repositories.rs` | every 6 h    | fetches every plugin repository's index, so a revocation applies without a person asking         |
| `ready.rs`        | per start    | pings a started server's game port and publishes `server.ready` when it answers                  |
| `updates.rs`      | on demand    | checks installed content for updates at startup, on reconnect, at launch and when an entry opens |

`runtime/event_hub.rs` fans events out to subscribed connections, filtered by id, and unsubscribes on disconnect.

## services/

One registrar per domain, each registering channels with one `on.handle::<C>(...)` apiece. `make_router()` is only the
list of `register()` calls. `guards.rs` holds the shared preconditions: a handler names its intent (`Intent::Read`,
`Idle`, or a `Hold` that takes the claim) and `server_for` / `instance_for` (`server_held` / `instance_held`) resolve the
entry and refuse whatever holds it.

| Registrar                | Channels                                                                                          |
|--------------------------|---------------------------------------------------------------------------------------------------|
| `lifecycle`              | `health.ping`, `app.info`, `daemon.status`, `daemon.stop`, `events.subscribe`, `job.list`, `job.cancel` |
| `config`, `cache`, `java` | `config.*`, `cache.*`, `java.*`                                                                  |
| `accounts`, `skins`      | `account.*`, `skin.*`, `cape.*`                                                                   |
| `process`                | `process.start\|stop\|list\|status\|logs`                                                         |
| `entry`                  | `entry.flavors\|versions\|loaders`, and each shared verb once per kind: `server.` and `instance.` `remove\|rename\|stop\|logs\|config.*\|icon.set` |
| `server`, `files`, `tasks`, `backup` | `server.*` (create, update, start, command, properties, worlds), `server.files.*`, `server.task.*`, `server.backup.*` |
| `instance`               | `instance.*` (create, update, launch, worlds, servers, recent)                                    |
| `content`, `modpack`, `sync` | `content.<source calls>`, `server.\|instance.` `content.*` and `modpack.*`, `sync.*`                |
| `transfer`, `screenshot` | `instance.export*`, `instance.import*`, `screenshot.*`                                                      |
| `net`, `host`, `image`   | `net.status`, `host.info`, `image.fetch`                                                          |
| `plugin`, `ui`           | `plugin.*` ([the catalogue reads](plugins.md#the-catalogue-and-what-a-front-end-reads) included); `ui` holds what a plugin's UI module reaches |

- **A verb both sides share is one channel per kind over one handler.** Params carry `EntryTarget { kind, entry }`,
  resolved by `guards::entry_for`, so a handler holds no per-side branch; `Channels::twins` registers the pair and
  fixes the kind from the channel. `server.modpack.install` and `instance.modpack.install` have their own handlers
  because a server install carries the EULA and a port.
- **`info` is static, `status` is live.** `info` answers descriptor, locations and disk footprint (a directory walk);
  `status` merges the record with live process state, so it is cheap to poll.
- `process.start` has no CLI verb: it is the supervisor's test seam for the end-to-end tests.

## hestiad stdin-relay

A hidden subcommand: `hestiad stdin-relay --pipe <name> -- <program> <args...>`. On Windows the supervisor starts a
Bedrock server through it; the relay parents the server, owns its stdin and serves the named pipe a later daemon
reconnects to. On unix the supervisor uses a FIFO and never runs it.

## Autostart

`autostart/` registers or removes the daemon as a login service per platform (`linux.rs`, `windows.rs`,
`unsupported.rs` behind one interface), driven by the `config` service when `autostart` is set. On Linux the entry runs
the daemon's own executable, except under an AppImage, where that path sits on a mount gone by the next login: there it
runs the image with `--daemon`, which has the desktop shell start the daemon through `Client::start` and exit without a
window.

## Stopping

`daemon.stop` takes `stop_processes`. A bare "stop the launcher" with a server running is ambiguous, so the third
meaning, ask, lives in the front-end: the CLI prompts on a terminal and refuses when piped, naming both flags. The
tray's Quit and the desktop's stop button leave workloads running. `stop_all_and_wait()` runs only when asked.
