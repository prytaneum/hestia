# Writing a plugin

*[← Architecture](../architecture.md)*

A plugin is a WebAssembly component that Hestia loads in a sandbox. It can only do what its user approved: what it may
reach is read from the component itself, shown in one prompt, and enforced on every call. This guide covers what exists
today; [the plugin kernel](../architecture/plugins.md) explains how the host works.

What exists today:

- The API package `hestia:kernel` (version `0.1.0`): logging, settings, secrets, notices and confirmations, background
  jobs, downloads, programs and local sockets, plus `wasi:http`. Hestia adds packages (all `0.1.0`) for what a plugin
  can do to the game: the host itself provides [`hestia:game`](game.md) (flavors, Java, accounts, processes), and
  Hestia's own plugins provide [`hestia:servers`](servers.md), [`hestia:instances`](instances.md) and
  [`hestia:content`](content.md), with the hooks and events each defines and the flavor, Java, content source and pack
  format a plugin can add.
- Rust through the `hestia-sdk` crate, which the CLI scaffolds. A TypeScript example that exports only `lifecycle`
  builds with `jco` (`examples/typescript/`); other languages can build against the WIT in `crates/sdk/wit/kernel/` with
  their own world, untested.
- The CLI tooling: `hestia plugin new`, `check`, `world`, `dev`, `test`, `pack` and `publish` ([the command
  reference](../cli.md#writing-a-plugin)).

## Getting started

You need a Rust toolchain; the project pins `wasm32-wasip2` in its `rust-toolchain.toml`.

```bash
hestia plugin new tidy        # a project in ./tidy
cd tidy
hestia plugin test            # cargo test, against the SDK's mock host
hestia plugin check           # build the component, then check manifest, component and plugin.grant
```

`new` writes:

| File                       | What it is                                                                    |
|----------------------------|-------------------------------------------------------------------------------|
| `plugin.toml`              | the [manifest](manifest.md): id, name, version, later scopes and commands     |
| `plugin.grant`             | the committed [lockfile](grant.md) of what the build asks for                 |
| `Cargo.toml`, `src/lib.rs` | a `cdylib` on `hestia-sdk` (`lifecycle` feature) with one plugin and one test |
| `rust-toolchain.toml`      | stable plus the `wasm32-wasip2` target                                        |
| `.github/workflows/ci.yml` | installs `hestia`, then runs `plugin test` and `plugin check`                 |

The generated `src/lib.rs` is the smallest plugin:

```rust
use hestia::log::{write, Level};
use hestia::{Error, Lifecycle};

struct Plugin;

impl Lifecycle for Plugin {
    fn init() -> Result<(), Error> {
        write(Level::Info, "tidy started");
        Ok(())
    }
}

hestia::export!(Plugin);
```

Each export is a cargo feature of `hestia-sdk` (`lifecycle`, `commands`, `settings-changed`, `on-schedule`,
`on-job-done`, `ui-requests`). `hestia::export!` exports exactly the ones enabled, so a plugin that does not need
`commands` does not carry it and is not asked to approve it.

To run it for real, turn on developer mode and let `dev` install and reload it:

```bash
hestia config set plugins.developer true
hestia plugin dev             # needs the daemon; rebuilds and reloads on every save, streams the plugin's log
```

## Using a built-in package

A package other than `hestia:kernel` has no wrapper in the SDK and no mock host. Generate bindings from its WIT (the
files in `crates/kernel/src/api/<package>/wit/`, beside the kernel's in `crates/sdk/wit/kernel/`) with the SDK's
re-exported `wit_bindgen`. Each package defines a `host` world (what a plugin imports) and, where it has providers, one
world each (`flavor-plugin`, `java-plugin`, `source-plugin`, `pack-plugin`); `hestia:servers`, `hestia:instances` and
`hestia:content` also define a `listener` world (their hook and events). The kernel's own test guests
(`crates/kernel/tests/guest-services/src/bin/`) are working examples, and they export everything, the kernel's
`lifecycle` and `commands` included, through the generated bindings; combining those with the SDK's `hestia::export!`
is untested:

```rust
hestia::wit_bindgen::generate!({
    path: ["wit/kernel", "wit/servers"],
    inline: "package acme:guard; world guest { include hestia:servers/listener@0.1.0; }",
    world: "guest",
    runtime_path: "::hestia::wit_bindgen::rt",
    generate_all,
});
```

`hestia plugin check` and `world` derive the grant from what the component imports and exports: an import asks for its
interface's permission, and exporting a hook, an event or a provider interface asks for the permission that interface
maps to. Importing or exporting `hestia:servers`, `hestia:instances` or `hestia:content` is a requirement on the
built-in that provides it: the install is refused without it and it cannot be disabled while the plugin needs it.
`hestia:game` is provided by the host itself and is always there. A plugin sees and changes only the servers and
instances in the [entries scope](permissions.md#entries) the user chose.

A hook that vetoes ends a [server start](servers.md#before-server-start), an
[instance launch](instances.md#before-launch) or a [content install](content.md#before-content-install) with one shared
error, `hook_vetoed`. It names the plugin, the hook (`before-server-start`, `before-launch` or
`before-content-install`) and the reason, which is the plugin's own text, capped and stripped of control characters.
The plugins after a veto are not asked.

## The guide

| Page                                    | Covers                                                                |
|-----------------------------------------|-----------------------------------------------------------------------|
| [The manifest](manifest.md)             | identity, scopes, commands, schedules, dependencies, limits           |
| [Permissions](permissions.md)           | what each import asks for, scopes, optional permissions, denials      |
| [Running work](commands.md)             | exports, commands, schedules, jobs, settings, notices, time budgets   |
| [`hestia:game`](game.md)                | flavors, Java, accounts, processes; the flavor and Java providers     |
| [`hestia:servers`](servers.md)          | servers, files, backups, tasks; `before-server-start`, server events  |
| [`hestia:instances`](instances.md)      | instances, launching; `before-launch`, wrappers, instance events      |
| [`hestia:content`](content.md)          | installs and updates, `before-content-install`, sources, pack formats |
| [A plugin's UI](ui.md)                  | UI modules, `@hestia/ui`, pages, widgets, actions, `Frame` pages      |
| [Testing and `dev`](testing.md)         | the mock host, `plugin test`, `world`, `dev`, developer diagnostics   |
| [The grant lockfile](grant.md)          | `plugin.grant`, `plugin check`, why a widening fails the build        |
| [Packing and publishing](publishing.md) | `pack`, `publish`, repositories, versioning, updates, revocation      |
