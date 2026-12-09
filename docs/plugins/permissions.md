# Permissions

*[← Writing a plugin](README.md)*

The API is the `hestia:kernel` WIT package. Each permission is exactly one import interface, so what a component asks
for is what it imports, and an interface the user did not grant is linked as a stub: its functions answer
`denied("<permission>")`, naming the permission. Calling a function adds its permission to the grant; each function's
rustdoc in the SDK says which. Run `hestia plugin world` to see what your build asks for.

## What needs a permission

| Interface                                               | Permission        | Tier         | Scope (manifest)    |
|---------------------------------------------------------|-------------------|--------------|---------------------|
| `log`, `app`, `messages`, `progress`, `settings`        | none              |              |                     |
| `data` (named locks), `permissions`, `types`            | none              |              |                     |
| `notify` (`notify`, `confirm`, `open-url`)              | none, budgeted    |              |                     |
| `badge` (`set-badge`)                                   | none, budgeted    |              |                     |
| `jobs` (`start`)                                        | none, budgeted    |              |                     |
| `secrets`                                               | `secrets`         | sandboxed    |                     |
| `download`, and `wasi:http`                             | `network:connect` | sandboxed    | `hosts`, `unhashed` |
| `programs`                                              | `process:spawn`   | unrestricted | `programs`          |
| `ipc`                                                   | `ipc:connect`     | unrestricted | `endpoints`         |
| `Frame` element (`frame` in `ui/hestia.json`)           | `ui:frame`        | sandboxed    |                     |

The permissions of the game packages are on their pages: [`hestia:game`](game.md), [`hestia:servers`](servers.md),
[`hestia:instances`](instances.md) and [`hestia:content`](content.md).

An *unrestricted* permission reaches native code or local services, and the prompt says so for that permission alone.
Your own files are the WASI `/data` preopen, which needs nothing: it is the only directory the plugin sees (backed by
`<data_home>/sandbox/<id>/`). The environment is empty, and TCP, UDP and name lookup are off; reaching outside goes
through the interfaces above.

## Network: `network:connect`

`hosts` lists exact names or `*.domain` wildcards, which match exactly one label and never a public suffix (`*.com` and
`*.github.io` are refused). Every request, from `download` or `wasi:http`, is held to https, no IP literal, no
credentials in the URL, a granted host, a resolver that refuses addresses inside the machine, 30 s and 32 MiB, and it is
checked again on every redirect. A plugin that is offline reaches nothing (`download` answers `offline`; check
`app::info().online`). A UI module's `fetch` from `@hestia/ui` is held to the same rules and the same `hosts`; it takes
a request body of at most 256 KiB and answers at most 10 MiB, and a refusal rejects with `denied`. A package with no
component asks for it by listing `wasi:http/outgoing-handler` in `ui/hestia.json` `interfaces`, which derives this
permission like a component's import; it cannot set `Host`, `Content-Length` or a connection header. Drawing an `Image`
derives `network:connect` with the `hosts` of `plugin.toml` as `fetch` does, and the Vite plugin lists the interface when
the built module keeps the element. An `Image` whose `src` is an `https://` URL is fetched by the daemon under the same
`hosts` (no `unhashed` entry), must be an image, and is refused for any other host; a `src` under `assets/` is read from
the package, which needs no host. Either shares the plugin's UI call limits with `fetch`, but an image queues for its
turn where a `fetch` is refused at once, so a page of images all draw; only one that waits about ten seconds shows the
placeholder.

`download::fetch(url, path, sha256)` streams into `/data`: `path` is relative with no `..`, every name valid on Windows too (no `\`, `:`, `con`, `nul.txt`, trailing dot or space),
directories are created, a fetch that would take `/data` past 8 GiB fails (so does one while your own writes have it over), the
file is staged as `.part` and renamed, and a link inside `/data` that leaves it is refused. Without a SHA-256 the host
must be listed in `unhashed`; prefer the checksum. `/data` is measured before each schedule tick; while it holds more than 8 GiB the plugin gets no ticks, and its other calls still run so it can delete files.

## Programs: `process:spawn`

```toml
[permissions."process:spawn"]
programs = [{ path = "/usr/bin/git", args = ["gc", "--auto"], os = "linux" }]
```

An entry is an absolute path, its exact arguments and optionally the one OS (`linux`, `windows`, `macos`) it is for;
only the current OS's entries are granted. Without `os` the path's form decides the platform. A unix path starts with
`/`; a Windows path is a drive path to an `.exe` (`C:\tools\tool.exe`), never a network (`\\server\...`) or device path. `programs::run(path, args)` must name a declared invocation. The program is
pinned by its SHA-256 when the user approves, so a program that changes fails its approval at the next start and is
refused at the call. It runs with no shell, an empty environment (Windows keeps the few system variables programs need to start), `/data` as its directory and at most 1 MiB of each
output stream, in its own process group that ends with the call. A program inside a plugin's sandbox directory or one of
Hestia's own binaries is refused.

On Windows the program does not run another program named without a path from `/data`, but Windows still loads a DLL
the program asks for and finds neither beside itself nor in the system folders from its working directory, which is
`/data`. A plugin can write `/data`, so approving a program trusts the plugin with what that program may load: this is
part of why `process:spawn` is unrestricted.

A program may also run the game, but only when its entry says `wrapper = true`
(`{ path = "/usr/bin/gamemoderun", args = [], wrapper = true }`). A `before-launch` hook of `hestia:instances` (see
`instances:patch`) may then ask for it, and the game's command line runs through it after the entry's arguments. The
prompt says so: the program "may run the game through it, which sees your session (account token)", since the command
line, environment and working directory are the game's. The mark is part of the approval, and adding it asks again. A
hook naming a program without the mark is refused. Every wrapper any plugin asks for is used, in plugin-id order with
the first outermost, and each runs as the file that was hashed, never by path: on Linux the outermost starts from its
held copy and each inner one is named `/proc/self/fd/N` of its own, inherited by the game's process; on Windows the
open handle stops the file being replaced while the game runs.

## Local sockets: `ipc:connect`

`endpoints` lists exact unix socket paths or Windows pipe names; only the current platform's form is granted, and
Hestia's own endpoint is refused. `ipc::connect` returns a connection with `write` and `read`, closed when dropped or
when the call ends (at most 8 open). Because the interface holds a resource it cannot be answered `denied`: a plugin
that imports `ipc` without the permission fails to load, and `ipc:connect` cannot be optional.

## JVM settings: the `jvm` scope

The `jvm` scope is for the launch-hook permissions of `hestia:servers` and `hestia:instances` (`servers:patch`,
`instances:patch`). It lists the JVM flags and `-D<key>` system properties a hook may adjust, written by
name. A name must be on Hestia's allowlist, matched exactly, and a hook may set it only to a value its rule allows. A
hook never chooses the garbage collector, loads code, runs a command or writes a file. Anything else is refused at
install. The prompt lists the settings and an update that adds one asks again. Server settings are changed through
`servers:manage`, not this scope.

| Name                          | Value                                                              |
|-------------------------------|--------------------------------------------------------------------|
| `-Xmx`, `-Xms`                | a size (`512M`, `4G`; `k`, `m`, `g`) from 256M to 64G              |
| `-Xss`                        | a size from 256K to 16M                                            |
| `-XX:+ParallelRefProcEnabled` | none (a flag)                                                      |
| `-XX:MaxGCPauseMillis`        | a whole number from 1 to 10000                                     |
| `-XX:G1HeapRegionSize`        | one of `1M`, `2M`, `4M`, `8M`, `16M`, `32M`                        |
| `-Dfile.encoding`             | `UTF-8`                                                            |
| `-Dsun.stdout.encoding`       | `UTF-8`                                                            |

A hook's answer is refused whole, and the plugin skipped as if it had failed, when a setting's name is not in the
plugin's `jvm` list or on the allowlist or its value does not fit the rule. The accepted flags go ahead of the entry's
own JVM options, and the JVM honours the last occurrence of a flag, so what the entry sets itself (its `memory`,
`jvm-args`, the defaults) wins: a hook supplies what the entry leaves open. The 64G cap is fixed because the kernel
cannot read the host's memory; where the engine composes the command it checks the heap against installed memory (and
`-Xms` against `-Xmx`) and drops every hook's flags for that start or launch when it does not fit.

A modpack's `memory` and `jvm-args` go through the same allowlist, but only when a plugin's pack format read the pack;
Hestia's own archive is not vetted. `kernel::jvm::check` takes the granted names, a name and its value and returns the
argument to pass (`-Xmx4G`, `-XX:MaxGCPauseMillis=200`, `-Dfile.encoding=UTF-8`, `-XX:+ParallelRefProcEnabled`).

## Optional permissions

Mark a permission `optional = true` in its `[permissions."<name>"]` table when the plugin can work without it. The
prompt shows it apart from the required ones, unticked. The user ticks it at approval or grants it later (`hestia plugin
grant <id> <permission>`), and revokes it the same way; a revoke halts the plugin's running commands. Until granted, its
interface answers `denied`, so adapt with `hestia::permissions::granted("secrets")` instead of failing. The plugin is
relinked on every change; a call already running keeps the link it began with.

An update keeps a granted optional permission only while it is optional in both versions with a scope no wider. One
added back after being dropped, or with a wider scope, arrives declined. An update that only adds an optional permission
does not ask again; one that makes an optional permission required does.

## Entries

Permissions that act on servers or instances take an **entries scope** the user picks (all, or chosen entries,
changeable with `hestia plugin entries`), never the manifest. No `hestia:kernel` permission takes it; `process:read` of
`hestia:game` does, and lists only the processes of the entries in scope, and so do the `instances:*` permissions of
`hestia:instances`, the `servers:*` permissions of `hestia:servers` and the entry-bound `content:*` ones of
`hestia:content`. A hook (`instances:patch`, `servers:patch`, `content:guard`) is asked only about the entries in scope.
`hestia::permissions::entries()` reports what the user approved.

`servers:files-read` and `servers:files` take both: the user's entries scope and a `paths` scope in the manifest, the
directories and files under a server's data directory the plugin may list, read or (with `servers:files`) change. A path
that is not under one, that leaves the list with `..`, that names a Windows device (`CON`, `NUL.txt`) or that names
`server.properties` (which holds the RCON password) is refused as `denied` before the call is made, and a manifest that
lists one is refused at install. A link that leads to `server.properties` is refused too, and an archive a plugin
unpacks loses its links.

A task a plugin saves keeps running only while the plugin is enabled, still holds the permission its action uses and
still has the server in its entries scope.

## A UI module

A plugin's UI module asks for permissions by what it imports, as a component does. The interfaces and topics listed in
`ui/hestia.json` fold into the same grant as the component's imports and exports, so one list is approved for the whole
plugin, and each interface needs exactly the permission its row above gives it. A topic a module subscribes to needs the
permission of that topic's interface (`servers:read` for `on-server-changed`). A module reaches every package's
permission interfaces and `app`, `permissions`, `settings`, `messages` and `notify`; `secrets`, `programs`, `ipc`,
`download`, `data`, `jobs`, `badge`, `log` and `progress` stay with the component, which the module asks through
`request` and `run`.

The daemon decides every call a module makes, as it does an import of a component: a call to an interface the grant
lacks answers `denied`, and an entry-scoped call outside the user's [entries](#entries) is refused. What a module's views
do beyond calls is the host's to limit: a module cannot draw outside the elements Hestia allows, name an entry or a
plugin of its own choosing, or send the user anywhere but its own pages, the library, settings and the entries in its
scope (a refused `navigate` is a thrown `denied`). The host also honours a `navigate` only while one of the plugin's
views is shown and right after the user pressed something in it.

## Pages of your own: `ui:frame`

The `Frame` element shows an `.html` file of the package's `assets/` for what Hestia's elements cannot draw. It bypasses
the element allowlist, so the user is told the plugin draws its own content, and the page sits below a bar that names
the plugin, which it cannot cover. The prompt says the plugin draws its own content and that a page that stops
responding is closed and paused: the page runs in the app's own web process, so one that never yields freezes the app
until Hestia notices (a few seconds), restarts the window on the same route and pauses the plugin, which the user
resumes from the paused notice. A bundle asks for it with
`"frame": true` in `ui/hestia.json` (the Vite plugin writes it when the built module keeps `Frame` and `assets/` holds
an `.html` file), and the package is refused unless that agrees with `assets/`: a page without `frame` is an error, and
so is `frame` without a page. A file under `assets/` whose name the host could not serve (each part is letters, digits,
`_`, `-` and `.`, not starting with `.`) is refused too. Nothing in `plugin.toml` declares it and it takes no scope.

The page runs in an iframe with `sandbox="allow-scripts"` only: an opaque origin, no forms, no popups, no navigating the
app. It is served from the package under `default-src 'none'`, with scripts, styles and images only from your
`assets/` directory (images also `data:`), never inline: point `<script>` and `<link>` at files of `assets/`. It cannot
fetch, frame anything or set `<base>`, so it loads nothing from the network. Only `.html`, `.js`, `.css`, `.png`, `.jpg`,
`.jpeg`, `.gif`, `.webp` and `.svg` files are served (an SVG as an image, never running script).

`@hestia/ui/frame` gives the page the module's bridge: `await connect()`, then `request`, `run`, `fetch` and the
`@hestia/ui/api/*` functions, under the same grant and limits (a `fetch` still goes through the daemon, to the hosts of
`network:connect`). With the Vite plugin, a `<script src="./chart.js">` of a page is built from the source beside it
(`chart.tsx`, `chart.ts` or `chart.jsx`) into one classic script, and the API functions and `fetch` it keeps are listed
in `ui/hestia.json` like the module's, so the grant is derived from them. `navigate` is not offered, because Hestia
cannot see a press inside the page.

## Approval and updates

The prompt shows the plugin's permissions with their scopes, its schedules, its requirements and its signer, and the
approval covers the exact package: one that changes between the prompt and the install is refused. An update asks again
when it adds a required permission, a scope entry (a host, an endpoint, an unchecked host, a program with another path,
arguments, digest or a new `wrapper` mark), a required package, an export or a schedule, or one that ticks more
often. The interfaces a new UI bundle imports count like a component's. Until the user approves, the installed version
and its bundle keep running under the grant they were approved with; the desktop starts a fresh frame on the new bundle
once the update is applied. A grant that widened because a dependency changed is caught earlier by
[the lockfile](grant.md).
