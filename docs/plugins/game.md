# `hestia:game`

*[← Writing a plugin](README.md)*

The Minecraft services the other packages share: flavors and their versions, Java runtimes, signed-in accounts and
running processes, plus the two extension points that add a flavor or a Java distribution. Version `0.1.0`; the WIT is
`crates/kernel/src/api/game/wit/game.wit`.

It is a **platform package**: the host provides it, so no built-in owns it. An import of it is always satisfied, it
never blocks or cascades a disable, and it cannot be turned off. A flavor provider therefore depends on neither
`servers` nor `instances`. The table is part of `kernel::table()`, so `hestia plugin check` derives its permissions like
any other. [Bindings and worlds](README.md#using-a-built-in-package) are the same as for the other packages.

## Interfaces

| Interface                | Permission       | Functions                                                                                    |
|--------------------------|------------------|----------------------------------------------------------------------------------------------|
| `flavors`                | `game:read`      | `offered`, `versions`, `loaders` for a side and an edition                                   |
| `java-read`              | `java:read`      | `installed`, `releases`                                                                      |
| `java-install`           | `java:install`   | `install`: waits for the job, from a vetted release                                          |
| `java-uninstall`         | `java:uninstall` | `uninstall`: an entry pinned to that runtime no longer starts                                |
| `accounts`               | `account:read`   | `signed-in`: names and ids, never a token                                                    |
| `processes`              | `process:read`   | `tracked`: only the processes of entries in the plugin's scope                               |
| export `flavor-provider` | `flavor:provide` | `flavors`, `versions`, `loader-versions`, `resolve-server`, `resolve-client`, `install-plan` |
| export `java-provider`   | `java:provide`   | `id`, `releases`, `resolve`                                                                  |

## Permissions

| Permission       | Tier         | Scope     | The prompt says                                                            |
|------------------|--------------|-----------|----------------------------------------------------------------------------|
| `game:read`      | sandboxed    |           | Read the game flavors and versions Hestia offers                           |
| `java:read`      | sandboxed    |           | See the Java runtimes installed and available                              |
| `java:install`   | sandboxed    |           | Install a Java runtime from a vetted release                               |
| `java:uninstall` | unrestricted |           | Uninstall a Java runtime, so an entry pinned to it no longer starts        |
| `account:read`   | sandboxed    |           | See the names and ids of the signed-in accounts, never their tokens        |
| `process:read`   | sandboxed    | `entries` | See what is running for the servers and instances you choose               |
| `flavor:provide` | unrestricted |           | Offer game flavors, choosing the code a server or instance runs            |
| `java:provide`   | unrestricted |           | Offer a Java distribution, choosing the runtime Hestia executes            |

`entries` is the user's [entries scope](permissions.md#entries), not a manifest key. The two `provide` permissions are
unrestricted because the plugin chooses what Hestia runs.

## Providing a flavor

A plugin that exports `flavor-provider` is asked for its `flavors()` when it starts. Each `flavor-decl` names its
edition, its sides, the platforms it runs on (empty is everywhere; one that does not run here is skipped), the content
kind its loader consumes, the prerequisites a machine needs and how a content platform names its loader. The host lists
it as `<plugin>.<id>`, next to the built-in `vanilla`, and resolves a bare name through the roster as
[Minecraft providers](../architecture/minecraft.md#editions-and-flavors) describes.

- `resolve-server` and `resolve-client` answer a profile: the jar or client, libraries, natives, arguments, and for a
  server either a Java runtime or a native executable (`server-runtime`). A server profile may name no path that leaves
  the server's directory; a client profile's library and native paths are held to the shared libraries folder under
  `meta/`.
- `install-plan` names the files a server needs that a profile cannot, for the flavors that build a jar.
- **The plugin never downloads.** Every `artifact` it names is fetched by the host under the plugin's own
  `network:connect` grant (its `hosts`), and one with no checksum only from a host the manifest lists in `unhashed`.

## Providing Java

A plugin that exports `java-provider` names one distribution (`id`, offered as `<plugin>.<id>`), its `releases` and, for
a major, OS and architecture, a `java-package`. The archive it names is downloaded by the host under the plugin's
hosts, and it must carry a checksum: `unhashed` does not apply.

## What happens to a provider

While the plugin is enabled the host lists what it offered. Disabling, replacing, removing or trapping it out withdraws
the offers; nothing on disk is touched. An entry created from a withdrawn flavor keeps its record and runs from what it
has:

- A server start never asks the provider, and an instance launch asks only for what the disk lacks: a download, which
  the flavor's policy vets, or a build. A launch with everything in place goes ahead.
- A version change, and a launch that needs a missing download or build, answer `plugin_disabled` naming the plugin
  (the flavor's id is `<plugin>.<id>`) until it is back.
- Creating an entry with the flavor, or asking the catalogue about it, fails `provider_unknown`, as does any other call
  that needs a withdrawn provider.

Each provider call has the event budget (5 s) and counts as work, so the plugin cannot be disabled under it.
