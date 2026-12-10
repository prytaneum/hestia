# Architecture

Hestia is a Minecraft launcher built as **one resident daemon with several thin front-ends**. This page is the map.
Each subsystem has its own page, linked [below](#subsystem-pages).

- New to the codebase: read this page, then the subsystem you are touching.
- Extending it: [contributing.md](contributing.md) has the recipes.
- Driving it: [cli.md](cli.md) is the command reference.

## The shape of it

The launcher core (accounts, downloads, Java, servers, instances, content) is a Rust library, the **engine**. One
long-lived process, `hestiad`, owns it. Every front-end is a thin client that talks to that daemon over a local socket.

```mermaid
flowchart LR
    CLI["hestia (CLI)"] --> SOCK
    DESK["hestia-desktop (Tauri + React)"] --> SOCK
    TRAY["hestia-tray"] --> SOCK
    SOCK{{"local socket<br/>unix socket / named pipe"}} <--> ROUTER
    subgraph daemon["hestiad"]
        ROUTER["router + services"] --> ENGINE["engine"] --> SUP["process supervisor"]
    end
    SUP -.->|"spawned, then independent"| GAME(["servers and game sessions"])
```

- **One core, many faces.** Business rules exist once. A server created from the CLI is the server the desktop lists.
- **The compiler enforces the boundary.** Only `daemon` depends on `engine` (`cargo tree -i engine` shows one consumer),
  so a front-end cannot reach launcher logic except over the socket.
- **Workloads outlive the launcher.** A running server or game session is not a child of the daemon. Stopping one is
  always something you asked for.

| Front-end | Binary           | Stack                 | Purpose                                                    |
|-----------|------------------|-----------------------|------------------------------------------------------------|
| CLI       | `hestia`         | clap + ratatui        | scripting and terminal use                                 |
| Desktop   | `hestia-desktop` | Tauri v2 + React/Vite | library, entries, skins, the settings of each entry        |
| Tray      | `hestia-tray`    | tray-icon + tao       | status and quick actions beside every serving daemon       |

## The crate graph

One cargo workspace under `crates/*`. An arrow is a dependency; a missing arrow is the guarantee.

```mermaid
flowchart TD
    client --> proto & common
    kernel --> proto & common
    host --> kernel & proto & common
    minecraft --> proto & common
    engine --> proto & common & kernel & host & minecraft
    cli --> client & common & proto & kernel
    daemon --> engine & host & kernel & proto & common & client
    tray --> client & common
    desktop -.->|"webview to bridge"| client
```

| Crate     | Role                                                                                              |
|-----------|---------------------------------------------------------------------------------------------------|
| `proto`   | wire contracts and domain types (serde), shared verbatim by both sides                            |
| `common`  | identity, paths, logging, crash reports, document schema ([below](#cross-cutting-code))           |
| `kernel`  | a plugin's rules: manifest, package, grant, trust, destination rules ([below](#the-plugin-kernel)) |
| `host`    | runs plugins: the registry, `Builtin`, the WASM sandbox, the vetted HTTP client                   |
| `sdk`     | `hestia-sdk`, the guest side of `hestia:kernel`; built natively (its mock) and, by plugins, for `wasm32-wasip2` |
| `client`  | typed SDK, one facade per domain over a `Session`; the socket or pipe transport and JSON envelope (`transport`); re-exports `proto` |
| `minecraft` | what is true of the game: versions, rules, launch plans, server protocols, game files; no launcher state |
| `engine`  | the launcher core; knows no socket; lists the built-in plugins it compiles in                     |
| `daemon`  | `hestiad`: router, services, job managers, the plugin registry, autostart; links `client` (transport, ping) |
| `cli`     | `hestia`; links `kernel` and not `host`: the author's commands apply the host's rules, no WASM    |
| `desktop` | Tauri shell; the UI is the root `frontend/`                                                       |
| `tray`    | `hestia-tray`                                                                                     |
| `xtask`   | repository code generators, `cargo xtask` (the TypeScript wire tables); not a default member      |

## A request, end to end

A plain call is request/response. A long-running one answers at once with a job id and streams progress.

```mermaid
sequenceDiagram
    participant F as Front-end
    participant S as client::Session
    participant D as hestiad router
    participant E as engine
    F->>S: client.server().list()
    S->>D: {v, channel: "server.list", payload, id}
    D->>D: decode params, check peer and account gate
    D->>E: engine.servers().list()
    E-->>D: Vec<ServerInfo>
    D-->>S: {v, ok: true, payload, id}
    F->>S: client.server().create(...)
    S->>D: server.create
    D-->>S: {id}
    D--)S: job events: progress ... done | failed | cancelled
```

## Where things live on disk

What is yours sits at the top level. What the launcher can regenerate sits under `meta/` and `cache/`.

```
<data_home>/
├── config.json          settings
├── accounts.json        signed-in accounts (owner-only)
├── plugins.json         the plugins you turned off
├── repositories.json    plugin repositories: pinned key, highest sequence seen
├── plugins.key          the key that vouches for the compiled plugin cache (owner-only)
├── plugins/<id>/        an installed plugin: package, approved digest, settings, secrets, UI state, badges (owner-only)
│                        (<id>.previous and <id>.staging exist only mid-update)
├── plugins/pending.json the plugins an install is bringing, only while it runs (owner-only)
├── sandbox/<id>/        the plugin's own files, its `/data`
├── servers/<slug>/      one directory per server
├── instances/<slug>/    one directory per instance
├── skins/               the skin library
├── shared/              the shared settings store (sync)
├── java/                installed Java runtimes
├── meta/                regenerable game files, compiled plugins and stored repository indexes
│   └── versions/ libraries/ assets/ natives/ plugins/ indexes/
├── cache/               content-addressed download cache
├── processes/           supervisor records and captured logs
├── tmp/                 downloads in flight; emptied at start
└── logs/                per-binary logs and crash reports
```

The data home resolves as `--home`, then `$HESTIA_HOME`, then a persisted pointer (`config set home`), then the
platform default (`~/.hestia`, `%APPDATA%\Hestia`). Portable and debug builds anchor at a `data/` directory inside their
own layout (`target/<profile>/data` in development), so neither touches your real directory.

The socket lives elsewhere: the runtime directory is ephemeral and per session, the data home is yours.

## Cross-cutting code

`crates/common` is UI-free and domain-free; every binary links it.

| Module     | Provides                                                                                                    |
|------------|-------------------------------------------------------------------------------------------------------------|
| `app`      | `NAME`, `ID`, `TRAY_ID`, `VENDOR`, `CHANNEL`, `VERSION`, `user_agent()`                                     |
| `paths`    | the data-home resolution above, `sibling_binary`, `install_scope`, `log_dir`, `config_path`                 |
| `logging`  | `init_logging(console_level, Option<FileLog>)`: the subscriber, the crash hook, a `LogGuard`                |
| `logging::crash` | the panic hook and `record()` for crashes that never touch the Rust stack (webview errors)            |
| `time`     | local-time stamps for logs and reports; backup archives are named in UTC                                    |
| `appimage` | `image()`, `host_env()`, `sidecar_env()`: the AppImage launcher's environment, undone where it matters      |
| `process`  | `detach()`: a child that outlives its parent                                                                |
| `fs`       | owner-only permissions, link-refusing reads, retried rename and remove, the file walk                       |
| `fs::atomic` | write-through-a-temp-and-rename                                                                           |
| `raster`   | `icon()`: a PNG or WebP's format from its header alone (square, 32 to 512 px, 256 KiB), never decoded       |
| `schema`   | `Document`, `load`/`save` with the `schemaVersion` stamp, quarantine of unreadable files and its notices    |

`install_scope` names the anchor of a portable or debug build. `client::transport` scopes the daemon endpoint with it. A build using
the per-user directory answers `None`.

**Logging.** Each binary writes to `<data_home>/logs/<binary>/` through up to three sinks:

| Sink               | Content                                                           | Use                                  |
|--------------------|-------------------------------------------------------------------|--------------------------------------|
| console (stderr)   | as requested; gated while a fullscreen CLI surface owns the tty   | interactive                          |
| `latest.log`       | Hestia's crates at the file level, dependencies at warnings       | the log you read                     |
| `debug/latest.log` | every target at trace (the WASM compiler at info)                 | resident binaries only (`hestiad`, desktop) |

`HESTIA_LOG` overrides every computed directive. `latest.log` rolls daily or at 20 MB into gzipped archives; the debug
log rolls at 200 MB. Tokens and RCON passwords never reach a log line; the `-vv` wire trace reports frame sizes, not
contents.

**Crash reports.** Every binary gets the panic hook from `init_logging`. A panic is logged and written to
`<data_home>/logs/crashes/` with message, location, backtrace, platform and the tail of the live log. All binaries share
that directory. Release builds use `panic = "abort"` and `strip = true`, so release backtraces are bare addresses.

## The plugin kernel

The plugin kernel is two crates. `crates/kernel` states what a plugin is: its manifest and package, the grant derived
from its component and the permission table of every package, repository trust, and which destinations a request may
name. `crates/host` runs plugins: the registry of built-in and WASM plugins, the sandbox, the typed `hestia:kernel` API
and each built-in's, installs, and the one HTTP client (`host::vetting`) that every request of Hestia goes through.
Neither depends on the launcher, so neither can reach it. `engine` implements `host::Builtin` and sends core downloads
through the vetting; `hestiad` owns the registry and the sandbox; `hestia` links `kernel` alone. The model and each
mechanism are on [the plugin kernel page](architecture/plugins.md); writing a plugin is in
[plugins/](plugins/README.md).

## Subsystem pages

| Page                                         | Covers                                                                            |
|----------------------------------------------|-----------------------------------------------------------------------------------|
| [The socket boundary](architecture/wire.md)  | contracts, the envelope, the client SDK, jobs, events, failures                     |
| [The engine](architecture/engine.md)         | the aggregate root, config, cache, downloads, Java, supervisor, accounts and skins |
| [The daemon](architecture/daemon.md)         | serve loop, router, runtime, job managers, autostart                              |
| [The plugin kernel](architecture/plugins.md) | the model, the registry, grants, trust, the sandbox, the API, built-in packages    |
| [Minecraft providers](architecture/minecraft.md) | editions, flavors, catalogues, profiles, materialize, the `minecraft` crate   |
| [Servers and instances](architecture/entries.md) | entry stores, provisioning, backups, sync, worlds, Bedrock                    |
| [Content and modpacks](architecture/content.md)  | the source seam, the managed-dir install model, datapacks, modpacks, update checks |
| [Import and export](architecture/transfer.md) | Hestia's archive, pack-format detection                                          |
| [Front-ends](architecture/frontends.md)      | CLI grammar and presentation, the desktop bridge and query layer, the tray        |

## Project status

`v1.0.0-beta.3`. Every capability works end to end, from wire contract to at least one front-end: vanilla instances
and servers (Java and Bedrock) with an RCON or stdin console, backups, in-place version changes, local content and
modpack files, import and export, shared instance settings, Microsoft sign-in, skins and offline operation.
Core carries vanilla, Adoptium and Hestia's own archive. The provider seams (flavors, content sources, pack formats,
Java distributions) are open to WASM plugins, and empty until one is installed: other loaders, content sources and pack
formats come from plugins. There is no known gap down to the oldest launchable versions.

## Conventions that hold everywhere

- **The disk is the registry.** Java runtimes, backups, servers, instances and finished processes are found by scanning
  a directory, not by consulting an index that can disagree with it.
- **Write through a temp, rename to commit.** Downloads, backups, installs and records stage to `.part` or `.staging`
  and rename on success. A restart reclaims anything abandoned.
- **A document says which schema it is.** Everything of the user's on disk carries a `schemaVersion`. One this build
  cannot read is set aside, never overwritten.
- **Validate at the edge.** Payloads decode through the contract, the config schema rejects unknown keys, and client
  paths are checked for escape.
- **Wire-in is one line, in one module directory** (see [contributing.md](contributing.md)).
- **Errors are typed.** `thiserror` in libraries, mapped to an `ErrorInfo` at the daemon boundary, `anyhow` at binary
  edges. A degraded but successful outcome rides on the result as a structured warning.
- **Never log tokens or secrets.** A launch must put the account token in the game's argv, so it is masked in the
  process record kept on disk and in the `ProcessInfo` a client renders. Only the in-memory spawn spec keeps it.
  Captured process logs are owner-only.

## Tech stack

Rust (edition 2021) under `rustfmt`, `clippy -D warnings` and `cargo-deny`.

| Area              | Crates                                                                 |
|-------------------|------------------------------------------------------------------------|
| Async + transport | tokio                                                                  |
| Serialization     | serde / serde_json                                                     |
| Logging           | tracing, flexi_logger                                                  |
| HTTP              | reqwest (rustls)                                                       |
| Crypto            | p256 (Xbox proof keys), sha1/sha2                                      |
| Archives          | `tar` + `flate2`, `zip`, all in-process                                |
| Game data         | fastnbt (`level.dat`)                                                  |
| CLI               | clap, ratatui                                                          |
| Desktop           | Tauri v2, React/Vite built with Bun, three.js for skin previews        |
| Tray              | tray-icon, tao                                                         |

## Testing

| Where                                  | What it pins                                                                              |
|----------------------------------------|-------------------------------------------------------------------------------------------|
| `crates/proto/tests/`                  | envelope and contract encodings, wire casing and omission rules, golden fixtures |
| `crates/engine/tests/`                 | persistence, the sign-in state machine, process-tree termination, provisioning, content, pack and Java flows against native test providers |
| `crates/engine/src/**`                 | unit tests beside the code: archive detection, schema stamping, sync reconciliation, download vetting     |
| `crates/minecraft/src/**`              | unit tests beside the code: launch plans, version and rule reading, catalogue parsing, game file formats  |
| `crates/client/tests/`                 | the SDK against a scripted daemon: marshalling, typed failures, timeouts, version mismatch, every way a job settles |
| `crates/daemon/tests/e2e.rs`           | a client-to-daemon round trip over a real socket                                          |
| `crates/engine/tests/fixture/`         | the native flavor and content source the flow tests drive; the pack format is in `flows/pack/replay.rs` |
| `frontend/tests/`                      | the message catalogue, pure helpers, and screens rendered against the mock daemon         |
| `packages/ui/tests/`                   | the `@hestia/ui` allowlist, hello and worker link, the worker runtime and the frame bootstrap, the wire codec against the host's vectors |
| `crates/desktop/isolation/`            | the real plugin frame and its worker reach no IPC or network and a fixture module draws a page, in both webviews (`isolation.yml`) |

```bash
cargo build                                    # every member but desktop and xtask
cargo clippy --all-targets -- -D warnings
cargo test
```

The frontend chain (`bun run generate:messages`, `check`, `typecheck`, `test`, `build`) is in
[contributing.md](contributing.md). CI runs `check` (fmt, clippy, test and the production-feature checks, on Linux and
Windows), `plugin-example` (`examples/typescript`), `frontend`, `ui` (`check`, `typecheck`, `test` and `build` in `packages/ui`), `desktop` and `deny`; `isolation.yml` runs the real-webview frame check when `crates/desktop` or `frontend` changes
([0011](decisions/0011-frame-isolation-is-proven-in-the-real-webviews.md)). See [packaging.md](packaging.md).

## Recording a decision

A non-trivial architectural choice gets a numbered entry in [decisions/](decisions/README.md) that states the rejected alternative.
