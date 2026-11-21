# `hestia:servers`

*[← Writing a plugin](README.md)*

Create, run, back up and edit the user's servers, and hear when they start and stop. Provided by the built-in `servers`
plugin, version `0.1.0`; the WIT is `crates/kernel/src/api/servers/wit/servers.wit`. Importing or exporting any of it is
a requirement on `servers`: an install is refused without it, and `servers` cannot be disabled while the plugin needs
it. [Bindings and worlds](README.md#using-a-built-in-package) are in the README.

A `server` argument is the server's id or its name. The ids a plugin hears and reads are the stable ones its
[entries scope](permissions.md#entries) lists, and every function below acts only on servers in that scope. A server
the plugin creates joins its scope.

## Interfaces

| Interface                    | Permission           | Functions                                                     |
|------------------------------|----------------------|---------------------------------------------------------------|
| `server-read`                | `servers:read`       | `list`, `details`, `status`, `ping`, `worlds`, `backups`, `tasks` |
| `server-manage`              | `servers:manage`     | `create`, `change-version`, `rename`, `remove`, `set-config`  |
| `server-control`             | `servers:control`    | `start`, `stop`, `restart`                                    |
| `server-console`             | `servers:console`    | `command`: runs a console command, answers its output         |
| `server-files-read`          | `servers:files-read` | `list`, `read` under the listed paths                         |
| `server-files`               | `servers:files`      | `write`, `make-directory`, `move`, `copy`, `remove`, `extract` |
| `server-backup`              | `servers:backup`     | `create`: waits for the backup job, answers its record        |
| `server-restore`             | `servers:restore`    | `restore`, `remove` a backup                                  |
| `server-tasks`               | `servers:tasks`      | `save`, `remove` a scheduled task                             |
| export `before-server-start` | `servers:patch`      | `check`: a [hook](#before-server-start)                       |
| exports `on-server-started`, `on-server-ready`, `on-server-stopped`, `on-server-changed` | `servers:read` | `handle`: [events](#events) |

`create`, `change-version` and `backup` wait for their job. There is no function that reads a server's logs,
`server.properties` (it holds the RCON password) or tokens. `set-config` writes a memory or `jvm-args` setting or a
`server.properties` key through the channel a person's `config set` uses.

## Permissions

| Permission           | Tier         | Scope                 | The prompt says                                                                                  |
|----------------------|--------------|-----------------------|--------------------------------------------------------------------------------------------------|
| `servers:read`       | sandboxed    | `entries`             | See your servers, their status, worlds, backups and tasks, and hear when they start and stop     |
| `servers:manage`     | unrestricted | `entries`             | Create, rename, reconfigure, change the version of and delete servers                            |
| `servers:control`    | sandboxed    | `entries`             | Start, stop and restart servers                                                                  |
| `servers:console`    | unrestricted | `entries`             | Run console commands on servers, which can do anything an operator can                           |
| `servers:files-read` | sandboxed    | `paths`, `entries`    | List and read the listed paths of servers, never server.properties                               |
| `servers:files`      | unrestricted | `paths`, `entries`    | Write, move, copy, delete and unpack files under the listed paths of servers                     |
| `servers:backup`     | sandboxed    | `entries`             | Back up servers                                                                                  |
| `servers:restore`    | unrestricted | `entries`             | Restore a backup over a server's world, or delete one                                            |
| `servers:tasks`      | sandboxed    | `entries`             | Schedule tasks on servers, each also needing the permission its action uses                      |
| `servers:patch`      | sandboxed    | `jvm`, `entries`      | Adjust the listed JVM settings when a Java server you choose starts, or stop it from starting    |

Managing, a console command, a file write and a restore reach native code or delete the user's data, so those are
unrestricted. Reading files is its own permission, so a plugin that only reads a mod's config never holds the right to
write. `entries` is chosen by the user at approval; `paths` and `jvm` are lists in the manifest:

```toml
[permissions."servers:files-read"]
paths = ["config", "mods/sodium.toml"]

[permissions."servers:patch"]
jvm = ["-Xmx", "-XX:MaxGCPauseMillis"]
```

[Paths](permissions.md#entries) are `/`-separated and relative to the server's data directory. A path that leaves the
list, climbs with `..`, names a Windows device or `server.properties` is refused, a link to it is refused too, and an
archive a plugin extracts loses its links.

**A task** a plugin saves needs `servers:tasks` and the permission its action uses: `servers:console` for a command,
`servers:control` for a restart, `servers:backup` and `servers:restore` for a backup, since every backup task prunes the
scheduled archives beyond its retention (7 when it names none). The task keeps running only while the plugin is
enabled, still holds that permission and still has the server in its scope.

## `before-server-start`

A hook: `check(server, so-far)` answers `proceed(settings)` or `veto(reason)`. It needs `servers:patch`, and the server
being started must be in the plugin's entries scope. It runs before a Java server starts, before it restarts (ahead of
the stop, so a veto leaves it running) and before it comes back from a version change; a start the daemon makes on its
own, a scheduled restart included, runs it too. A Bedrock server has no JVM and is not asked.

- Hooks run in plugin-id order, 2 s each. `so-far` is what the plugins before this one asked for, and a name set again
  by a later plugin takes its value. A plugin that fails, traps, times out or is already in the call chain is skipped.
- A setting is `{ name, value }`: a flag (`-XX:+ParallelRefProcEnabled`, no value), `-XX:Name=value` or a `-D`
  property. `name` must be in the plugin's `jvm` list and on Hestia's
  [allowlist](permissions.md#jvm-settings-the-jvm-scope), and `value` must fit its rule. A setting that does not
  fails the whole answer, which is then skipped as if the plugin had failed. A heap the host cannot hold
  (`-Xmx` over installed memory, `-Xms` over `-Xmx`) drops every hook's flags for that start.
- The flags go ahead of the server's own JVM options. The JVM honours the last occurrence of a flag, so what the
  server sets itself (its `memory`, `jvm-args`, the defaults) wins; a hook supplies what the server leaves open.
- `veto` is the only answer that stops the start, and it stops the plugins after it too. The start fails with
  `hook_vetoed` naming the plugin, the hook (`before-server-start`) and the reason, which is the plugin's own text,
  capped and stripped of control characters. The same error ends a [launch](instances.md#before-launch) or a
  [content install](content.md#before-content-install).

## Events

Each topic needs `servers:read` and is delivered only for servers in the plugin's scope, through the plugin's inbox and
event budget (see [the kernel](../architecture/plugins.md#topics-and-hooks)). `handle` answers `result<_, plugin-error>`.

| Export              | Payload                         | When                                                              |
|---------------------|---------------------------------|-------------------------------------------------------------------|
| `on-server-started` | `server`                        | the process was spawned                                           |
| `on-server-ready`   | `server`                        | the server answered a ping, so it accepts players                 |
| `on-server-stopped` | `server`, `success`, `exit-code`| the process ended; one that ended while the daemon was down is announced once the plugins have started, with no exit code |
| `on-server-changed` | `server`                        | its record, settings, content, world, backups or tasks changed; a removed server is not announced |

A server still running when the daemon restarts is not announced as started again, so `ready` and `stopped` can arrive
for one with no `started`; `status` tells what runs.
