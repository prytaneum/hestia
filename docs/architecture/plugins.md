# The plugin kernel

*[← Architecture](../architecture.md)*

Hestia is a small kernel run by plugins. One registry holds two kinds: **built-in** plugins (Hestia's own native code,
registered through the same model) and **WASM** plugins (sandboxed, signed, approved by the user). This page covers the
model and the `kernel` and `host` crates; [contributing.md](../contributing.md#add-a-built-in-plugin) has the recipes
and [plugins/](../plugins/README.md) is the author guide.

## The model

|                          | Built-in                                | WASM                                         |
|--------------------------|-----------------------------------------|----------------------------------------------|
| Code                     | Rust compiled into `hestiad`            | a component in a `.hplugin` package          |
| Trust                    | Hestia itself: no grant, no prompt      | sandboxed, signed, the user approves a grant |
| Version                  | the app version                         | its own, updated from a repository           |
| Provides an API          | a WIT package it owns                   | not yet                                      |
| Defines extension points | yes: export interfaces others implement | no                                           |
| Fills extension points   | yes, natively                           | yes, by exporting the interface              |
| Can be disabled          | yes, unless an enabled one needs it     | yes                                          |
| Removed                  | no                                      | yes                                          |

- **The registry** (`crates/host/src/registry/`) lists every plugin with its id, kind, version, state, what it
  provides and what it requires. `plugin.list` reads it. States: `enabled`, `disabled`, `failed`, `needs_approval`,
  `needs_update`, `missing_dependency`.
- **Ids** are one namespace across both kinds; a WASM plugin cannot take a built-in's id or a CLI verb.
- **A contract names its owners** with `const OWNERS: &'static [&'static str]`; the router answers `plugin_disabled`
  naming the first that is off. Each owner of an admitted call or job counts as running until it settles.
- **The API** is typed WIT, one package per providing plugin, all at one version, with one import interface per
  permission. A component's permissions, dependencies and contributions are read from its imports and exports, never
  declared, so a manifest cannot ask for less or more than the code uses. `hestia:kernel` is the base; the host adds
  the platform package `hestia:game`, and each built-in adds its own ([below](#built-in-packages)).
- **Extension points** are export interfaces defined in the package of the plugin that consumes them. A plugin fills one
  by exporting it; exports are found per interface, so one added later reads as not provided. The kernel's own:
  `lifecycle`, `commands`, `settings-changed`, `on-schedule`, `on-job-done`, `ui-requests`.
- **Dependencies** are a package a component imports (provided by a plugin) or a `[dependencies]` entry in the manifest.
  They resolve at inspect, before any code runs, and one prompt covers the plugin and everything it brings.

The choices behind the model are recorded in [decisions/](../decisions/README.md).

## The two crates

`crates/kernel` holds what reads and judges a package, and links no WASM runtime: the manifest parse, the component
shape, the grant derivation (for the current platform, or for every one) with the permission tables, the version gates,
the `.hplugin` and index formats, and the destination rules (`vetting::Hosts`). `cli` depends on it alone.
`crates/host` holds what runs a plugin: the registry, `Builtin`, the sandbox, the package APIs, installs, repository
fetching and the HTTP client that applies the destination rules. It depends on `kernel`, and only `engine` and `daemon`
depend on it.

A built-in implements `Builtin` (a descriptor with `provides` and `requires`, plus `enable` and `disable`) and is
enabled in dependency order. Disabling is refused, naming every enabled plugin that needs it, unless the caller confirms
(`cascade`), which disables those first; it is also refused while it or any plugin of the cascade has work running (an
admitted call or job, or a live process the host-work check reports), checked before any is stopped, so a refusal
changes nothing. The disabled ids persist in `plugins.json`; start-up never enables what the user turned off, so a
plugin whose requirement is off stays `failed`. Neither crate depends on the launcher, so neither can reach it.
`hestiad`'s runtime builds the registry from `engine::builtins()` and the router consults it for owner gates.

## The built-in plugins

`servers`, `instances` and `content` are the built-ins (`crates/engine/src/builtin/`). Each is a descriptor: its code
stays in the engine and the daemon's services, and the descriptor is what makes it a plugin that can be turned off.
`content` requires neither entry plugin, so a player who never hosts can turn `servers` off and still install mods.

- **Owners.** A contract names its plugin through `OWNERS`. `server.*` is `servers`; `instance.*`, `sync.*` and
  `screenshot.*` are `instances`; the catalogue calls `content.*` are `content`. A verb both kinds share is one channel
  per kind (`server.stop`, `instance.stop`), and one that acts on content (`server.content.add`,
  `instance.modpack.status`) names `content` plus the kind's plugin, so it is refused while either is off. The core
  catalogue calls (`entry.flavors|versions|loaders`) and `process.*` belong to no plugin.
- **Disabled means not managed, not not run.** Disabling never touches data: entries, backups, settings and installed
  content stay. Its channels answer `plugin_disabled`, and the daemon's own work for it (a scheduled task, an update
  check, an auto-update) skips. What is installed keeps working: a launch still deploys the installed content while
  `content` is off.
- **A flavor's plugin.** An entry whose flavor comes from a plugin that is disabled or removed keeps its record and runs
  from its built profile; a version change answers `plugin_disabled` naming that plugin. [What happens to a
  provider](../plugins/game.md#what-happens-to-a-provider) says which calls need it.

## Packages and the grant

WASM plugins sit in the same registry. A package is a directory with `plugin.toml` (identity, the API version it was
built against and the scope of each permission that takes one) and `plugin.wasm`, each read only as a regular file under
a size cap. `plugin.inspect` derives the **grant** from the component's top-level imports and exports without compiling
it: each `hestia:kernel` interface maps, through the package's table, to a permission with a tier, so a manifest cannot
ask for less or more than the code uses. Another `hestia:` package is a requirement an enabled built-in must provide,
except the platform package `hestia:game`, which the host provides; anything else but `wasi:` is refused, and a `wasi:`
package the table lists (`wasi:http`) goes through it like any other without becoming a requirement. The
`approval_digest` covers the id, the exact manifest and component bytes (or none), the bundle's digest, each permission
with its scope (its unhashed hosts and, for each program, its arguments, pinned digest and `wrapper` mark), and the requirements, never Hestia's
prompt text; `plugin.install` refuses a package that no longer derives it, and start-up recomputes it and lists a
changed package `failed` without running it. A permission the grant lacks links as a stub
whose functions answer `denied(<permission>)`; an interface with a function that has no error to answer with cannot be
denied. A manifest's `[dependencies]` (`id = "^1.2"`, caret ranges only, at most 16) names other plugins, built-ins
included, and is part of the grant. `plugin.inspect` (and the release and update inspections) resolve it before any code
runs: each dependency must be installed, enabled and at an accepted version, or be listed by an added repository (the
one that vouched for the dependent first, then the others, each index fetched once and the next repository tried when a
download fails), which then joins the plan after what it needs itself. What an installed dependency declares is walked
too. A cycle, a chain over 8, a plan of more than 32 plugins or a package that cannot be installed is refused
(`plugin_invalid`), an unresolvable dependency is `plugin_missing_dependency`. The inspection carries the `plan`, each
plugin to install with its own signer and grant, and its `approval_digest` covers all of it, so one prompt approves the
whole install and a plan that moved since the prompt is `plugin_changed`. Everything that can still refuse the call (a
built-in a plugin needs, the chosen optional permissions, a busy plugin, a dependent's range) is checked before anything
is installed. An install then adds the plan's plugins first, in order, each with no optional permission and no entries,
and removes them again, with their `sandbox/<id>`, if one fails or does not start; the members are written to
`plugins/pending.json` meanwhile, so a crash is undone at the next start, before anything starts, unless the plugin is
already stored under the recorded digest (the plan finished and only its record was left). Enabling starts what a plugin
needs first, and start-up orders installed plugins the same way; one whose dependency is not installed at an accepted
version, or whose imported package no enabled built-in provides, is listed `missing_dependency`, one whose dependency is
installed but off stays `failed`. A built-in declared as a dependency counts like any other: disabling it is refused or
cascades. Removing a plugin another installed plugin declares is refused, and so is an update that leaves a dependent's
range. Installs, enables, disables and removals run one at a time. The daemon runtime owns one `host::Sandbox` (none
if it cannot start, and WASM plugins are then listed but never run): compiled components under `meta/plugins/`, vouched
for by `plugins.key`; `app.info` reports online only while the network is reachable and offline mode is off; installed
plugins start after recovery, off the accept loop; a plugin that reaches the trap limit is disabled and stays so across
restarts, and removing one deletes its cache entry.

## Trust and repositories

A WASM plugin comes from a directory (a dev install) or from a repository. A dev install is refused unless
`plugins.developer` is on, and it runs only while it is: the daemon tells the registry when the setting changes, so
turning it off lists every dev install `failed` (enabling one answers why) and turning it on starts them again.
Installing a directory whose id is already a dev install replaces it as an update does (`.previous` swap): its settings,
secrets and schedule runs stay, `grant::carry` keeps the optional permissions granted, and the choice in the call is
ignored.

A repository is added from a link (`plugin.repo.inspect`, then `plugin.repo.add`) and kept with a pinned minisign key
(`repositories.json`). Its `index.json` names its own id (`repository`) and its public `key`, and a signature under any
other key, or naming any other key, is refused (`TrustError::IndexKey`). The link is the index URL, optionally with
`#key=<key>`: with it the index must verify under that key, which came out of band, and the preview is `verified`;
without it the index is verified under the key it names, which only proves it is self-consistent, so a front-end must
show the fingerprint and have the user trust it on first use. `plugin.repo.add` fetches again and pins the key only if
its fingerprint is the one the user accepted (`TrustError::Unaccepted` otherwise), and a key that stands for Hestia is
refused from either path. The id is the index's, held to the plugin id rule. The index lists per plugin id the author's
key and the releases: the URL, SHA-256 and size of each `.hplugin`, and optionally the `name` (64 characters),
`summary` (200), `icon` (`url`, `sha256`, `size` up to 256 KiB) and `readme` (the same, up to 64 KiB) of its newest
release, for front-ends to show. The text is held to the manifest's plain-text rule and each file URL must be https
without a login; an index without them is as valid as before. The signature's trusted comment, `hestia-index <repository> <sequence>
<expires>`, must match the body, so it cannot be lifted onto another repository or a longer life; an index below the
highest sequence seen is a replay, one past `expires` is dead, and one that expires more than 30 days out is refused.
Index and package fetches go through `vetting` on the repository's host and the hosts its signed index names.

A release is a `.hplugin`: a zip of `plugin.toml` and `plugin.minisig`, `plugin.wasm` unless `ui/hestia.json` is there
instead, and optionally an `icon.png` or `icon.webp`, a `README.md` and the bundle (`ui/`, `assets/`, `messages/`, at
most 256 members and 4 MiB unpacked). The author signs, with their own key,
`hestia-hplugin-v1\n<id>\n<version>\n<sha256 plugin.toml>\n<sha256 plugin.wasm, or ->\n<sha256 icon, or ->\n<sha256 readme, or ->\n<bundle digest, or ->\n`
(the manifest's id and version), never the archive bytes; the bundle digest is the SHA-256 of the sorted lines
`<path> NUL <sha256 of the member>`, and the approval digest covers it too. A package with no component derives its
grant from `ui/hestia.json` and compiles nothing; with both, one grant comes from the union of the two. It is accepted
only when the index verified under the repository key, the file
matches the index's digest and size, and the signature verifies under the author key the index lists for that id. An
entry beyond those, a second icon, a directory, a path with `\` or `..`, a path with `/` that is not a bundle member
(plain names under `ui/`, `assets/` or `messages/`, no Windows 8.3 alias), a symlink or a duplicate (for a bundle member,
a name equal to another under NTFS case folding) is refused, and each entry is read under the caps of a loose package,
counted as it decompresses. The icon is at most 256 KiB and
checked by its header only (`common::raster`: a PNG or non-animated WebP, square, 32 to 512 pixels a side); it must be
the format its entry name says (APNG and animated WebP are refused), and the manifest names an `icon` exactly when the
package carries one, with a matching extension. A package is installed with the icon under `plugins/<id>/icon.png` or
`icon.webp`, never at the manifest's path, and an update replaces or drops it. The icon grants nothing, so the approval
digest does not cover it; the author's signature does. A developer directory reads the file the key names through the
same no-link read as the manifest, and a link on any folder of its path is refused too. Start-up reads an installed icon
as it reads the manifest and the component: one deleted, corrupted or accompanied by the other format fails the plugin's
load. The readme follows the same rules as the icon: UTF-8 of at most 64 KiB, named by the manifest's `readme` exactly
when the package carries it, installed as `plugins/<id>/README.md`, outside the approval digest and inside the
signature. Keys are compared by their ed25519 bytes, never by minisign's key id. `trust::OFFICIAL_KEYS` (none yet) are
Hestia's: a repository cannot pin one, and only a package signed by one is shown as official, so no index can make
another key official.

The approval record (`approval.json`) keeps the approved grant, the choice made within it (the optional permissions
granted and the entries scope), the source (dev, or the repository with its key and the author's key) and any
revocation; the repository and author key enter the approval digest, and the prompt shows the repository and the
author's fingerprint. An update must be listed by the repository under the key that vouched for the install and signed
by the same author key, whatever the index now says; an author-key change is refused, not applied. It replaces the files
through a `.previous` directory: a version that fails to link or to start is rolled back, and a restart restores the
previous version of an update that never finished (a finished one renames `.previous` to `.staging` before deleting it,
and `remove` deletes both). It asks for approval again when `grant::widens` finds a permission, a scope entry (host,
endpoint, unchecked host, or program by path, arguments, digest and a new wrapper mark), a required package, an
export or a schedule (a new one, or one that ticks more often) the approved grant lacked; nothing updates without the
digest of what was shown.

Every repository's index is fetched when the daemon starts, after recovery, and every 6 hours while online. A version
the index revokes is marked in its record, disabled and listed in the `revoked` of `plugin.updates`, so it never starts
again. A repository that was removed and added again starts from sequence 0, which is also how to recover one whose
stored sequence a stolen key pushed out of reach.

## The catalogue and what a front-end reads

These reads serve a front-end that lists plugins (the desktop's [Plugins page](frontends.md#the-plugins-page) uses all
of them; the CLI's `plugin readme` prints the readmes). None is a job and none touches an entry. `PluginInfo` carries
the manifest's `summary` and `hasIcon`/`hasReadme`; a built-in's come from its `Descriptor` (`summary`, `readme`,
`icon`, all embedded), which `Plugins::new` holds to a plugin's own limits.

- **`plugin.grant`** answers an installed plugin's `InstalledGrant`: the approved `grant`, the permissions it `granted`
  (every required one and each optional one that is on) and its `signer` (absent for a directory install). It is a read
  of its own rather than a field of `PluginInfo`, because `plugin.list` is polled by every guard and only a detail view
  needs the grant. Refused for a built-in, which holds none.
- **`plugin.icon`** answers a plugin's icon as `{ image: { mime, bytes } }` (the `image.fetch` result shape), read from
  its package or its built-in descriptor and never the network; `image` is absent when it has none. `PluginInfo.hasIcon`
  says whether to ask, so a list never calls it per row for a plugin without one.
- **`plugin.readme`** answers a plugin's readme as `{ text }`, from the same places, `text` absent when it has none.
- **`plugin.listing.readme`** answers a catalogue listing's readme before install: the file the accepted index lists
  (or, after a restart, the stored copy), fetched under the repository's policy and held to its size and digest.
- **`plugin.ui.state`** and **`plugin.ui.set-state`** read and write what the user chose about a plugin's UI:
  `paused` (set by the desktop after repeated watchdog kills) and `keepLive` (widget ids). It is a
  `schema::Document` at `plugins/<id>/ui.json` (owner-only), carried through an update with the other files of the
  directory and deleted with it on removal. A write merges the fields it names, refuses a built-in and a `keepLive`
  id the manifest does not declare as a widget, and publishes `changed { plugins }`. An update and a disable (cascade
  included) clear `paused` and keep `keepLive`; a rollback restores the directory as it was.
- **`plugin.badges`** lists the marks an enabled plugin has put on its `nav` pages (`{ plugin, page, count? }`, no
  `count` for a dot), read from `plugins/<id>/badges.json`. A change publishes `changed { badges }`, a scope of its own
  because a plugin may badge far more often than plugins change.
- **`plugin.ui.call`**, **`plugin.ui.subscribe`**, **`plugin.ui.unsubscribe`**, **`plugin.ui.fetch`** and
  **`plugin.ui.request`** are what a plugin's UI module reaches the daemon through; the desktop names the frame's own
  plugin and nothing else decides it (`Plugins::ui_call`, `registry/bridge.rs`). A call runs the interface's adapter as the plugin
  ([0016](../decisions/0016-a-ui-module-calls-what-the-package-tables-leave-to-it.md)): the
  interface must be on the UI list, its permission granted, and every entry it touches in the `entries` scope (the
  router's gate, as for WASM). Arguments are capped at 256 KiB; a plugin has 8 calls in flight, 50 calls a second (a
  token bucket) and, for a function marked `@long`, 2 in a pool of their own, and a call over any of them answers
  `busy`. A call waits as long as its function's `timeout` in the generated table: the contracts its adapter calls, or
  an hour for a long call, which waits for its job; the desktop waits the same plus a margin. The answer is a
  `PluginUiReply`: `value`, or `error` for a `plugin-error` case, which is also how a plugin that is off (`denied`) and
  a request with no free slot (`busy`) answer. Only an unknown plugin, one with no UI module, a malformed `locale` and a
  request that times out or traps fail the channel.
  `subscribe` admits a topic under the same grant and answers a subscription id; a plugin holds at most 64 per
  connection and each spends a token of the same 50 calls a second, `busy` over either. The registry offers each
  event of that topic to the subscription when the plugin is enabled, holds the permission and has every entry the
  event is about in scope (`registry/watch.rs`), through a bounded inbox that drops an event when it is full. Each
  admitted event is pushed as `plugin.ui.event { subscription, plugin, interface, event }` to the subscribing
  connection alone (`EventHub::send_to`); `unsubscribe` ends one subscription (only its connection may), and a closed
  connection drops all of its own. `fetch` is the module's network
  ([0017](../decisions/0017-a-ui-modules-fetch-runs-in-the-daemon-under-the-wasm-network-policy.md)): the request is
  made in the daemon by the function `wasi:http` uses (`runtime/exchange.rs`), so it holds the same rules (https, the
  `network:connect` hosts, no non-public address, no credentials in the URL, 30 s, a redirect answered as it is) and
  answers a refusal as `denied("network:connect")`. It is a long call (the pool of 2), takes a request body of at most
  256 KiB and answers at most 10 MiB, which must fit one frame as base64; the module's `fetch` follows redirects
  itself, each hop vetted again. `request` asks the plugin's own `ui-requests` export, with the entry of the view the
  module asked from (`useRequest()`; the desktop maps the view's root to the entry it drew) or none, and an entry must
  be in the scope; a plugin with no component or no export answers `unsupported`. `plugin.ui.packages` lists the WIT
  package versions this daemon's tables serve a module, which is what a module's hello is judged against. None of them
  logs an argument or an answer: the log names the plugin, interface, function, size, duration and outcome.
- **`plugin.ui.console`** carries a line of a module's worker console to the plugin log (`Plugins::ui_console`,
  `registry/console.rs`), as `console: "<line>"` under the `plugin` target. It writes only in developer mode and only
  for an enabled plugin with a UI module, cuts a line at 2 KiB and passes at most 20 lines a second per plugin; the
  lines over the rate are dropped and counted in one line (`N console lines dropped`), written by the next admitted
  line or, when none comes, when the window ends. The worker applies the same limits before it posts and the desktop
  forwards only in developer mode, clipping a line to 2 KiB, so a runaway loop does not flood the bridge. It always
  answers.
- **`plugin.repo.browse`** answers the `Catalogue` of every added repository: `entries`, `revoked`, `failed` and
  `stale`.

**Browse.** A `CatalogueEntry` is one listing: its repository, id, `name`, `summary`, `author` (the SHA-256 fingerprint
of the author's key, the value of `SignerInfo.fingerprint`, never the key), the newest version the index does not revoke
and `icon` and `readme` (whether the listing has each). Browse fetches each repository through the same `fetch` and `accept` as
`plugin.updates`, so it has the same side effects: `accept` raises the repository's recorded sequence and disables an
installed version the index revokes, and each is reported in `revoked`. The contract declares no `CHANGES` (a plain
browse changes nothing a client renders); the handler publishes `changed { plugins, ids }` only when `revoked` is not
empty, through the helper the 6-hourly watcher uses. A repository that answers but is refused (a bad signature, a
replay, an expired or malformed index) lands in `failed` with the reason. Repositories are fetched together and the call
may take five minutes (`TIMEOUT`).

**The stored index.** Every index `accept` takes, and the one `repo add` fetches, is also written as
`meta/indexes/<repository>/index.json` and `index.json.minisig` (through `common::fs::atomic`); `repo remove` deletes the
directory. It is regenerable, so it sits under `meta/`. When the fetch fails (the repository is unreachable, vetting or
offline mode refuses the request, or it answers an HTTP error status: all `TrustError::Fetch`; or an I/O failure),
browse loads the stored copy, re-verifies it under the pinned key (signature, repository, subject, and a sequence equal
to the recorded one; expiry is not checked), answers its entries and names the repository in `stale`. A copy that no
longer verifies is deleted and the repository lands in `failed`. So does a repository that answered with an index that
failed verification, which is never replaced by an older copy of what it refused. The stored index serves display only:
install, inspect, update and revocation always fetch fresh, so an expired copy authorises nothing. After a restart the
stored copy also answers a listing icon, so an icon fetched once still shows offline
([remote images](engine.md#remote-images)).

**What an update adds.** `UpdateInspection.added` is `grant::additions(approved, new)`, computed beside `grant::widens`,
which is `additions(..).widens()`, so a front-end never re-derives it. A `GrantAdditions` lists the `permissions`
(a new required one; one that stopped being optional, with its whole scope; one whose scope gained values, with only
the gained values), `requires`, `dependencies`, `contributes` and `schedules` (new, or ticking more often). A new
optional permission arrives declined and does not widen, so it is reported apart in `newOptional`. `widened` is
`added.widens()` or a plan that brings members (they are in `inspection.plan`, not in `added`). The icon, the readme and
the listing's `summary` and `name` are not in the grant; the manifest's `summary` does change `approval_digest`, which
hashes the exact manifest bytes.

## Network vetting

`vetting` is the one network policy: every request and download, core or plugin, is held to https, a granted host (a
wildcard matches one label and never a public suffix), a resolver that refuses addresses inside the machine, a time and
size cap, and a checksum or a declared unhashed host, rechecked on every redirect. The engine's core callers state their
hosts in `engine::net::hosts`.

## The sandbox

`host` holds the WASM sandbox (`runtime/`): one wasmtime engine for the daemon, a fresh store and instance per
call, run as async calls that yield on every 10 ms epoch tick, so each call's wall-clock budget (`init` 10 s, an event
such as `settings-changed` 5 s, a hook 2 s, a UI request 10 s) also bounds a guest waiting inside a host call, and
dropping the call stops the guest. Memory is capped at 256 MiB across all of a call's memories under the pooling
allocator, which also caps a component at 2 memories, 2 tables and 4 core instances so one plugin cannot take the pool.
A full pool (16 instance slots, `Limits::with_pool_slots`) answers `Exhausted`, which is the host's capacity and never
counts as a trap. At most 4 calls per plugin and 16 overall run at once; the rest wait for a slot within their budget.
The third trap in ten minutes is reported as `TrapLimit`, and the registry disables the plugin. WASI has no sockets and
an empty environment; what reaches outside the plugin is `wasi:http`, `download`, `programs` and `ipc`, below.
Compiled components are cached under `meta/plugins/`, one entry
per plugin, each tagged with HMAC-SHA256 under a per-install key kept outside `meta/`; an entry whose tag does not cover
its source, the engine and its bytes is recompiled, never loaded. The API is `hestia:kernel@0.1.0` (`types`, `log`,
`app`, `data`, `settings`, `secrets`, `messages`, `progress`, `notify`, `badge`, `jobs`, and `download`, `programs` and
`ipc` in a world of their own, `reach`, which a toolchain that keeps every world import, such as `jco`, leaves out of a
plugin that does not use them; exports `lifecycle`, `settings-changed`, `commands`, `on-schedule`, `on-job-done` and
`ui-requests`) in `crates/sdk/wit/kernel/`. `crates/sdk` (`hestia-sdk`, MIT OR Apache-2.0, a default member, built
natively for its mock and for `wasm32-wasip2` by plugins) always carries the imports and enables one export per
cargo feature;
`hestia::export!` exports the enabled ones. A component's exports are found per interface, a missing one meaning not
provided. In developer mode a trap logs the guest backtrace (function names from the component's name section, file and
line when it carries DWARF; the engine always keeps DWARF, which costs some memory per compiled component, bounded by
the trap limit) and every `denied` a plugin gets, from a missing permission, an entry outside its scope or a host,
program or endpoint outside its grant, names its function (`denied: <interface>#<function>`) under the per-call log cap;
outside developer mode the error a call returns is the root cause alone. On native builds `hestia::mock` answers every
import from memory and denies what the grant a test sets lacks, scopes included; it reads each gated interface's
permission from the WIT doc ("Permission `x`"), which `crates/host/tests/wit.rs` keeps equal to the table, and
`crates/sdk/tests/mock.rs` runs in the root `cargo test`. The tests build the guests in `crates/host/tests/guest/` and
`guest-services/` once per run; `examples/typescript/` builds a `lifecycle`-only plugin with `jco` under Bun in CI.

## Version gates

A package's WIT version is the API version; the table of each package states it, and the stability of an interface
marked `@since`, `@unstable` or `@deprecated` (`Table::versioned`, `Table::stability`). The manifest's optional `api` is
the version the plugin was built against: `plugin.inspect`, install and start-up refuse an `api` that is not the version
the component imports, a `hestia:` import or export that is not on the host's `0.y` line (`0.0.z` exactly), is a
pre-release or is later than the host's, and an interface newer than the version that names it. An `@unstable` interface
is refused unless the package is a dev install (which runs only in developer mode); a real one needs `features: [...]`
in the host's `bindgen!` and is then protected only by this gate. An import of a deprecated interface is a
`PluginImportDeprecated` warning in the `Inspection`, which `hestia plugin` prints. Without `api` only the imports and
exports are checked. Version attributes live on interfaces only. The built-in's table must state its package's version
and parseable stabilities, or `Plugins::new` refuses it. `crates/host/tests/wit.rs` keeps the tables equal to the WIT
and fails a changed WIT of the kernel or a built-in package under an unchanged version (`crates/sdk/wit/snapshot.txt`;
the policy is in `crates/sdk/wit/README.md`).

## Built-in packages

| Package            | Provided by         | Defines                                                           | Author page                          |
|--------------------|---------------------|-------------------------------------------------------------------|--------------------------------------|
| `hestia:game`      | the host (platform) | flavors, Java, accounts, processes; the flavor and Java providers | [game](../plugins/game.md)           |
| `hestia:servers`   | `servers`           | servers, files, backups, tasks; a start hook; server events       | [servers](../plugins/servers.md)     |
| `hestia:instances` | `instances`         | instances, launching; a launch hook; instance events              | [instances](../plugins/instances.md) |
| `hestia:content`   | `content`           | installs; source and pack providers; an install hook; an event    | [content](../plugins/content.md)     |

A built-in exposes a WIT package of its own in two places: its table (`crates/kernel/src/grant/tables/`, listed in
`tables::built_in()`; `Plugins::new` looks up the package a built-in `provides` there and merges it into the kernel's,
refusing a row outside the package, an interface or permission already in another table, and a provided package with no
table), and in `crates/host/src/api/<package>/` the WIT, the adapter (the generated `Host` traits, converting to its
contracts and calling `HostCalls`) and the calls into the extension points it defines (`Sandbox::extend`; a malformed
extension export fails the load). Importing the package is a requirement on that built-in: an install is refused without
it, a restart leaves the plugin `failed`, and the built-in cannot be disabled while an enabled plugin needs it.
`HostCalls` is the router as the plugin: the daemon's `RouterCalls` routes as
`Caller::Plugin(chain)`, and `run_job` waits for the job's `done` and cancels the job if the plugin stops waiting. Every
call enters its plugin into the `Chain` before it runs, so a plugin already in the chain, or a chain deeper than 8, is
refused before anything runs. A provider the host asks (a flavor, Java, content source or pack format) continues the
chain of the call that led there, and a job continues the chain of the handler that started it, so a plugin whose call
reaches its own provider is refused rather than left waiting on itself. The `probe` feature compiles the test built-in
`hestia:probe`, which `host`'s tests drive with `tests/guest-services/src/bin/consumer.rs`.

The tables and their `PACKAGE` names are in `kernel`, and `tables::built_in()` lists every built-in package (one line
each). `kernel::table()` is the kernel's and platform's tables plus all of those, so `hestia plugin check` derives a
grant against the same tables the registry builds.

A **platform package** is a table with no built-in: the host provides it, so an import of it is always satisfied, it
never blocks or cascades a disable, and `Plugins::new` refuses a built-in that provides the same package. Its table is
part of `kernel::table()` (`grant/tables/game.rs`), so the CLI's author tooling derives the same grant as the daemon.
`hestia:game` (`api/game/`) is the first: `flavors`, `java-read`, `java-install`, `java-uninstall`, `accounts` and
`processes` (narrowed to the entries in the plugin's scope), and the extension points `flavor-provider` and
`java-provider`. A plugin that exports one is asked for its offer when it starts; while it is enabled the registry tells
the host's `Providers` (the engine, which lists each as `<plugin>.<id>` in its rosters) and withdraws it when the plugin
is disabled, replaced, removed or trapped out. Every call goes back through the registry, so the trap limit applies and
a stop ends it; it counts as running, so the plugin cannot be disabled under it, and calls on one plugin may overlap.
Every file a provider names is downloaded by the host under the hosts the plugin
was granted.

### Topics and hooks

A package also defines **topics** and **hooks**, export interfaces the emitting plugin calls (`hestia:instances` has
`before-launch` and the `on-instance-*` events, `hestia:servers` `before-server-start` and the `on-server-*` events,
`hestia:content` `before-content-install` and `on-content-changed`).
The table maps an exported interface to a permission like an imported one, so exporting a topic needs its read
permission (and appears in the grant); a topic whose permission depends on its payload is split into one interface per
permission. An exported package of a built-in (not the kernel's, not `hestia:game`'s) is a requirement on that built-in
exactly like an import: an install is refused without it, and disabling the built-in is refused or cascades. A topic is
delivered to each enabled plugin that exports it, holds that permission and has every entry the event names in its
`entries` scope (the emitter passes stable ids), through a per-plugin inbox of 256 with one delivering task. Events
wait there for the plugin's event budget (30 in a burst, one more each second, apart from its wake-ups, so a flood
never starves its schedules or `jobs.start`); only a full inbox drops, the oldest first. Each event is checked again
just before it is delivered: it goes only to the guest that was queued for, and only while that guest still exports the
interface, holds the permission and has the entries in scope. A relink (a permission change, an update, a reinstall)
drops the queue; a narrowed scope drops only the events it no longer covers. A hook (2 s) runs over the plugins that
export it, hold its permission and have the entry it is about in their `entries` scope, in id order, for a call made
through the caller's `Chain`, each seeing the result of the one before; a plugin that fails, traps, is already in the
chain or times out is skipped, and only an explicit veto stops the rest. `instances:patch`, `servers:patch` and
`content:guard` take the entries scope for that reason, and a hook that can veto has a permission of its own, never the
package's read permission. The test built-in defines the topics `on-entry-opened` (`probe:entries`) and `on-echoed`
(`probe:read`) and the hook `before-echo` (`tests/events.rs`).

The servers hook runs before a Java server starts, restarts (before the stop, so a veto leaves it running) or comes back
from a version change. A start the daemon makes on its own (a scheduled restart) passes an empty chain; an update a
plugin asked for passes that plugin's chain, so the plugin is not asked about the restart it caused. Its topics are
published in order: `started` as the process is spawned, `ready` when the server answers a ping, `stopped` when the
process ends or, for one that ended while the daemon was down, once the plugins have started. A server that kept running
across a daemon restart is not announced as started again.

The instances hook runs first in a launch job, before any session is replaced. Its answer carries JVM settings and
wrappers. Settings go through `kernel::jvm::check` (the plugin's granted names, the allowlist, the value rule) and the
engine applies them as [the JVM settings rule](../plugins/permissions.md#jvm-settings-the-jvm-scope) says. A wrapper is
a `process:spawn` program the manifest marks `wrapper = true`: the host hashes and holds it, every plugin's wrapper is
chained in plugin-id order, and each starts from its held copy, never by path.

The content hook is not a call the router makes but a gate the content jobs and the version-change jobs carry
(`engine::InstallGate`, built by the daemon in `runtime/managers/gate.rs` with the caller's chain). The engine asks it
once per request (which names one content kind), after the job resolved what it will write and before it writes any of
it; a plugin already in the call chain is skipped. A warning rides on the result as `ContentInstallWarned`. The gate
also answers which hosts a direct URL that no source recognises may be fetched from: the calling plugin's granted ones,
or any public host for a person. The operations that ask are listed on
[the author page](../plugins/content.md#before-content-install).

A veto from any of the three hooks is the one error `ErrorInfo::HookVetoed { plugin, hook, reason }`
([its shape](../plugins/README.md#using-a-built-in-package)). It ends the start, launch or job. Only an automatic
update recovers: a server's skips that update, and an instance's launches with what is installed.

## Optional permissions and the entries scope

A permission the manifest marks `optional = true` (`[permissions."probe:read"]`, alone or beside its scope) arrives
declined: the user ticks it at approval (`Choice.optional`) or grants it later (`plugin.permission`, `hestia plugin
grant`), and the plugin is relinked, a declined interface answering `denied(<permission>)`. The mark must be on a
permission the component needs, and on one every gated interface of which can be answered `denied` (`grant::deniable`:
not `wasi:` nor `ipc`, which hold resources and fail the load instead); an exported interface is not checked, since a
declined one is simply not delivered or called. A choice naming a permission that is not optional is refused. Granting
waits for a plugin with no command running; a revoke narrows, so it halts them, and a call already in flight keeps the
link it began with until it ends. `hestia:kernel/permissions` (no permission) answers `granted(permission)` and
`entries()` (`ids` empty when `all`), so a plugin adapts to what was approved.

An update keeps a granted optional permission only while it is optional in both versions with a scope no wider
(`grant::carry`); one that was dropped and added back, or whose scope widened, arrives declined, and one that was
required and became optional stays granted. An update that adds an optional permission does not ask again; one that
turns an optional permission required does.

A permission whose table row has `ScopeKind::Entries` takes the **entries scope**, which the user chooses (all, or
listed stable ids, at most `EntryScope::MAX_IDS`) rather than the manifest: at approval, or later with `plugin.entries`
(`hestia plugin entries`), or with the update that adds the permission. The daemon resolves every reference a client
names (an id or a name) to a stable id and refuses one that resolves to nothing or to two entries. The scope is one per
plugin, stored with the approval (`approval.json`, `choice`) and kept outside the digest, so a permission that gains the
scope reaches nothing until the user picks. Every write to it, and to the optional choice, goes through `Store::amend`,
one lock over each record rewrite, a swap and a removal, so none loses another's field and none recreates a removed
plugin.

## The gate

The gate is the daemon's `RouterCalls`, not a handler. An adapter can only call a contract that implements
`proto::access::EntryAccess` (and `JobAccess` for a job), which has no defaults: `touches` lists the `EntryTarget`s
(kind and reference) a call acts on, and `creates` the ones it made, a contract that does neither returning an empty
list on purpose. `RouterCalls` resolves each target through the engine to the entry's stable id and refuses the call
with `entry_out_of_scope` (the plugin sees `denied(<permission of the interface>)`) unless every one is inside the scope
of every WASM plugin in the call chain, so a plugin cannot reach through another what it may not reach itself. What a
call or a job's `done` made joins the caller's scope, and persists. The registry's own `plugin.*` channels refuse a
plugin caller (`person_only`).

## Network, programs and endpoints

Three kernel permissions carry a manifest scope the sandbox enforces on every call (`runtime/reach.rs` reads it from the
grant). A plugin that is offline reaches nothing: `download` answers `offline` and `wasi:http` refuses.

- `network:connect` (`hosts`, and `unhashed` for the hosts, among them, that may serve a download with no checksum) is
  the plugin's `vetting::Policy`. `wasi:http` (through `wasmtime-wasi-http` with its own `send_request`; the guest
  follows redirects itself and each hop is vetted again) may reach any granted host. `download` streams into `/data`
  through a `cap-std` directory handle on it, so no link the plugin plants is followed out; the file is staged as
  `.part` (unlinked if the call stops) and renamed into place, and needs a checksum or an unhashed host. A path is
  valid when every name is valid on every OS (no `\`, `:`, device names such as `con` or `nul.txt`, trailing dot or
  space), and a plugin's `/data` is held to 8 GiB in all (`Limits::with_data_quota`): a download that would pass it fails. A plugin's own writes through `/data` cannot be stopped as they happen, so the quota holds on the unattended path: `/data` is measured before each schedule tick (on Windows every stream of a file counts, since a plugin can write `name:stream`), and a tick that finds it over the quota is refused (`OverQuota`). The plugin's other calls still run so it can free the space.
- `process:spawn` (`programs`, unrestricted) lists invocations: `{ path, args, os }`, an absolute path, its exact
  arguments and, optionally, the one OS (`linux`, `windows`, `macos`) it is for (without `os`, the path's form decides:
  `/...` is unix, `C:\...` is Windows); only the current OS's entries are granted. The path is judged for its own
  platform on every machine (`grant/program.rs`), before any file is opened: unix paths start with `/`; Windows paths
  are `C:\...\name.exe` drive paths, with no UNC, `\\?\`, `\\.\`, stream, wildcard or device name. `derive` reads no file; the registry then pins each program by its sha256 (a regular file under 256 MiB,
  checked on the opened handle) off the async executor, so a program that changed fails its approval at the next start
  and is refused again at the call. A program inside a plugin's sandbox (`sandbox/`), or one of Hestia's own binaries,
  is refused, since the plugin could rewrite the first and the second would reach Hestia without its gates. What runs is what
  was hashed: on Linux the program is copied into a sealed `memfd` while it is hashed and that copy is executed; on
  Windows the file is held open without write or delete sharing until the process has started; elsewhere the start is
  by path, after a check that the path is still the hashed file. It runs with no shell, an empty environment (Windows
  keeps `SystemRoot`, `SystemDrive`, `windir`, `ComSpec` and `PATHEXT`, `TEMP`/`TMP` are `/data`, and
  `NoDefaultCurrentDirectoryInExePath` stops it and its children running a program the plugin put in `/data`; a DLL the
  program cannot find elsewhere is still loaded from `/data`, which the unrestricted tier accepts), `/data` as its
  directory and output capped at 1 MiB, in its own process group (a job object on Windows, joined while the process is
  still suspended) that is killed when it ends or the call stops. Output is read for a short grace after the program
  ends, so a process that left the group cannot hold the call.
- `ipc:connect` (`endpoints`, unrestricted) names exact unix socket paths or Windows pipe names; only the current
  platform's form is granted. The daemon's own endpoint, any pipe in Hestia's `hestia-` namespace and a pipe name Windows
  would normalise (`.`/`..`, separators, trailing dots) are refused, and a socket is judged again at connect time as the
  file it resolves to, so a symlink to Hestia's socket is refused, and the path the server turns out to be bound to is judged too, which closes a swap of a directory on the path between the check and the connect; the busy-pipe wait ends after a few seconds.
  `connect` returns a connection resource with
  `write` and `read`, closed when dropped or when the call ends. A plugin whose `ipc` permission was not granted fails
  to load, like one whose `wasi:http` was not: those interfaces hold resources, which cannot be answered with `denied`.

## The jvm scope

A permission whose table row has `ScopeKind::Jvm` takes a `jvm` list: the JVM flags and `-D` properties a launch hook
may adjust. `derive` refuses a name off the allowlist in `grant/jvm.rs` (`GrantError::Jvm`), and `kernel::jvm::check` is
the check the launch hooks make at call time: the name must be granted, on the allowlist, and its value inside the
entry's rule; it returns the argument for the command line. `instances:patch` and `servers:patch` take it. The
allowlist is in [permissions](../plugins/permissions.md#jvm-settings-the-jvm-scope).

## The paths scope

`servers:files-read` and `servers:files` take a `paths` list (`ScopeKind::Paths`) beside the user's entries scope
(`Table::entries_too`). `grant/paths.rs` judges each path lexically, the same on every OS, both when `derive` reads the
manifest (`GrantError::Path`) and before each call is made: `/`-separated and relative to the server's data directory,
no `..`, backslash, colon, Windows 8.3 alias or device name (`CON`, `NUL.txt`, `COM1`), and `server.properties` (the
RCON password) refused in any spelling NTFS reads as it. The lexical check is the first line. A plugin's calls reach the
files through `FileTree::for_plugin`, which also refuses whatever resolves to `server.properties` (compared as
canonical paths, so a link, an 8.3 alias or another case cannot get past it) and unpacks a tar without its links.

A task a plugin saves (`server-tasks::save`) records the plugin (`ServerTask::saved_by`, set by the daemon from the
call's chain). Each scheduled run checks that the plugin is still installed and enabled, still holds the permission the
action uses and still has the server in its entries scope (`Plugins::may_run_task`); otherwise the run is skipped and
logged at info.

## Services

The services a plugin calls reach the host through the `Services` trait the sandbox is given (`with_services`); the
defaults provide nothing, so `settings` answers `unsupported` and `confirm` is declined. `/data` is the only WASI
preopen and holds the plugin's own files (`<data_home>/sandbox/<id>/`); settings and secrets are schema documents in
`<data_home>/plugins/<id>/`, apart from `/data` so no link in it reaches them, read once and kept in memory per plugin
(`secrets.json` owner-only, a file that is not a valid document set aside, one that cannot be read failing the call
rather than reading as empty; the same holds for `plugins.json` and `repositories.json`). On Windows owner-only is a
protected DACL for the current user and SYSTEM (`common::fs`). An id is lowercase letters, digits and `-`, never a
name Windows reserves, and a plugin id never a route of the plugin manager (`kernel::id`). The grant, not `secrets`,
refuses a plugin the user did not grant it. `data.try-lock` takes a named lock that lasts until `unlock` or the end of the call, however it ends. `messages` renders at most 16
arguments into 4 KiB. `notify`, `confirm` and `open-url` never draw anything themselves: the daemon publishes
`plugin.notice`, `plugin.question` (answered by `plugin.answer`, which names the plugin, and withdrawn by
`plugin.question.closed`) and `plugin.link`, and the desktop draws each with the plugin's name. A call allows five
notices and a plugin ten across its calls, then one more every 5 seconds; a call allows one question and one link; only a call a person started may ask (`settings-changed` is one), its budget pauses
while the person decides, and the sandbox declines after two minutes. `open-url` takes what the network policy allows
for a URL nobody granted. Only a front-end that subscribes as drawing plugins (`events.subscribe` with `drawsPlugins`,
the desktop) is asked; with none connected a question is declined and a link refused. Progress counts only in a job, and
`cancelled` is the call's own. `badge.set-badge`, WASM-only and with no permission, spends a notice of the plugin's
budget (five a call, the same ten-token bucket) and answers `busy` past either. It goes through `Services::set_badge`:
`Plugins::set_badge` refuses a plugin that is not enabled and a page that is not a declared `nav` page, and writes
`plugins/<id>/badges.json` (a `Document`, carried across an update's swap) off the runtime in `spawn_blocking`. The
daemon's `Surface` publishes `changed` with scope `badges` when it changed. `plugin.badges` reads the files of the
enabled plugins that have a component, listing only pages their manifest declares as `nav`. A disable, including the
one a trap limit causes, clears them, and an update keeps only the `nav` pages the new manifest still declares, none
for a version with no component. `Sandbox::change_setting` stores a value the user changed and then calls
`settings-changed`; `Sandbox::store_secret` stores one the user entered.

## Commands, schedules and jobs

A plugin's manifest declares its **commands** (a name, a summary and typed arguments: string, integer or boolean) and
its **schedules** (`every = "30m"`, a whole number of minutes, hours or days, counted from the last run). A manifest
declares at most 32 commands and 8 schedules, and no command is named `help` nor argument `help` or `version`, which the
CLI's parser keeps. The component must export `commands` for the first and `on-schedule` for the second, or the install
is refused. Schedules are part of the grant (`Grant.schedules`: id and interval), because they act without anyone
asking: the prompt lists them and `widens` flags a new one or one that ticks more often; a new command needs no new
approval, a person starts it. `plugin.run` runs a command as a job (for a person, never for a plugin that calls the
channel): it has the command budget of an hour, reports `progress` (only the latest report is kept, so a plugin
reporting in a loop queues nothing), may `confirm` because a person started it, and is cancelled cooperatively through
`progress.cancelled`. A cancel gives the plugin a grace of 5 s (the event budget) to return; one still running is
dropped, which stops the guest and releases the named locks it held, and the job reports `cancelled`. What it wrote to
`/data` stays. A plugin with a command running cannot be disabled, removed or updated (`PluginBusy`); developer mode
turned off, the plugin's trap limit and the daemon stopping stop its commands outright. `jobs.start` (in `base`: no
permission, only the budget below) queues one of the plugin's own commands the same way (never another plugin's: the
plugin is whoever the call runs as), not as a person, and when that job ends, outside the job, the plugin's
`on-job-done` hears its id and outcome. Each `jobs.start` and each schedule tick spends a wake-up: 30 in a burst, one
refilled per second per plugin, and a tick that finds none is skipped. The daemon checks the schedules once a minute
(`Plugins::run_due`, plugins side by side). The last run of each schedule is kept as unix time in
`plugins/<id>/schedules.json`, started at install and at enable: a run missed while the daemon was down or the machine
asleep is made up once at the next check, and a clock set back counts from its new time and never repeats a run.
Everything a command run shows (`plugin.notice`, `plugin.question`, `plugin.link`, and its `closed`) carries the job id,
passed to the host through the `Services` calls, so a front-end that started the run subscribes to that id and draws
only its own, and counts as a surface only for that run's questions; the CLI does this for `hestia <plugin> <command>`,
the desktop still draws every plugin's. A plugin id may not equal a top-level `hestia` command
(`proto::naming::CLI_VERBS`, kept equal to the parser by a CLI test). Commands and schedules are exports, so an update
that adds the `commands` or `on-schedule` export widens the grant and asks again; only an enabled plugin runs either, so
a directory install left `failed` while developer mode is off answers no command and ticks no schedule.
