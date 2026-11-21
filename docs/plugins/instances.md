# `hestia:instances`

*[← Writing a plugin](README.md)*

Read, create, launch and change the user's game instances, adjust or stop a launch, and hear when a session starts and
ends. Provided by the built-in `instances` plugin, version `0.1.0`; the WIT is
`crates/kernel/src/api/instances/wit/instances.wit`. Importing or exporting any of it is a requirement on `instances`.
[Bindings and worlds](README.md#using-a-built-in-package) are in the README.

An `instance` argument is the instance's id or its name; what a plugin hears and reads is the stable id its
[entries scope](permissions.md#entries) lists. Every function acts only on instances in that scope, and an instance the
plugin creates joins it.

## Interfaces

| Interface                     | Permission         | Functions                                                                                  |
|-------------------------------|--------------------|--------------------------------------------------------------------------------------------|
| `instance-read`               | `instances:read`   | `list`, `info`, `worlds`, `servers` (the multiplayer list), `screenshots`                  |
| `instance-manage`             | `instances:manage` | `create`, `rename`, `remove`, `config-get`, `config-set`, `update`                         |
| `instance-launch`             | `instances:launch` | `launch`: waits for the launch job, answers the running session; `stop` one session or all |
| export `before-launch`        | `instances:patch`  | `check`: a [hook](#before-launch)                                                          |
| export `on-instance-launched` | `instances:read`   | `handle`: an [event](#events)                                                              |
| export `on-instance-exited`   | `instances:read`   | `handle`: an [event](#events)                                                              |
| export `on-instance-changed`  | `instances:read`   | `handle`: an [event](#events)                                                              |

`update` moves an instance to another game version and waits for the job; a downgrade is refused unless
`allow-downgrade`; a modpack that moves with the version is first put to the
[content guard](content.md#before-content-install). `rename` answers the id, which a new name does not change.

## Permissions

| Permission         | Tier         | Scope            | The prompt says                                                                                                                                                                                         |
|--------------------|--------------|------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| `instances:read`   | sandboxed    | `entries`        | See the instances you choose, their worlds and what happens to them                                                                                                                                     |
| `instances:manage` | unrestricted | `entries`        | Create, change, move between game versions and remove the instances you choose                                                                                                                          |
| `instances:launch` | sandboxed    | `entries`        | Launch and stop the instances you choose                                                                                                                                                                |
| `instances:patch`  | sandboxed    | `jvm`, `entries` | Adjust the JVM settings listed for each launch of the instances you choose, run the game through a program marked as a wrapper (which sees your session, including the account token), or stop a launch |

Managing is unrestricted because it removes instances and moves them between game versions. `entries` is chosen by the
user at approval; `jvm` is a list in the manifest, and a wrapper also needs `process:spawn`:

```toml
[permissions."instances:patch"]
jvm = ["-Xmx", "-XX:+ParallelRefProcEnabled"]

[permissions."process:spawn"]
programs = [{ path = "/usr/bin/gamemoderun", args = [], wrapper = true }]
```

## `before-launch`

A hook: `check(instance)` answers `proceed(adjustment)` or `veto(reason)`. It needs `instances:patch` and runs for each
launch of an instance in the plugin's entries scope, in plugin-id order, 2 s each. A plugin that fails, traps, times out
or is already in the call chain is skipped. An `adjustment` is `{ jvm, wrapper }`.

- **`jvm`** is a list of `{ name, value }` settings, at most one per name (`none` for a flag).
  [The JVM settings rule](permissions.md#jvm-settings-the-jvm-scope) says which names and values pass, and how the
  flags combine with the instance's own options.
- **`wrapper`** is the path of a program the plugin holds under `process:spawn` with `wrapper = true` in its manifest
  entry. The game's command line runs through it, after the arguments the grant lists, so it sees the whole command,
  the session's account token included, and the prompt says so. A path that is not a granted wrapper is `denied` and
  the plugin is skipped. Every plugin's wrapper is used, in plugin-id order with the first outermost, and each runs as
  the file that was hashed at approval, never by path ([programs](permissions.md#programs-processspawn)).
- **`veto`** stops the launch, and the plugins after it are not asked. The launch fails with `hook_vetoed`
  ([its shape](README.md#using-a-built-in-package)).

Unlike the servers hook, this one is not told what earlier plugins asked for.

## Events

Each topic needs `instances:read` and is delivered only for instances in the plugin's scope, through the plugin's inbox
and event budget (see [the kernel](../architecture/plugins.md#topics-and-hooks)). `handle` answers
`result<_, plugin-error>`.

| Export                 | Payload                                 | When                                             |
|------------------------|-----------------------------------------|--------------------------------------------------|
| `on-instance-launched` | `instance`, `session`                   | the session's process was spawned                |
| `on-instance-exited`   | `instance`, `session`, `played-seconds` | a session ended                                  |
| `on-instance-changed`  | `instance`                              | a call or job that changes the instance finished |
