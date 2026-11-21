# `hestia:content`

*[← Writing a plugin](README.md)*

Search content sources, install and update what servers and instances run, guard installs, and add a content source or
a modpack format. Provided by the built-in `content` plugin, version `0.1.0`; the WIT is
`crates/kernel/src/api/content/wit/content.wit`. Importing or exporting any of it is a requirement on `content`, which
requires neither `servers` nor `instances`. [Bindings and worlds](README.md#using-a-built-in-package) are in the README.

An `entry` argument is `{ kind, id }`: the kind (`server` or `instance`) and the entry's id or name. The entry-bound
functions act only on entries in the plugin's [entries scope](permissions.md#entries); `sources`, `search`, `project`
and `versions` name no entry.

## Interfaces

| Interface                       | Permission        | Functions                                                                                 |
|---------------------------------|-------------------|-------------------------------------------------------------------------------------------|
| `content-read`                  | `content:read`    | `sources`, `search`, `project`, `versions`, `installed`, `check-updates`                  |
| `content-install`               | `content:install` | `add`, `remove`, `enable`, `hold`, `set-version`, `update`, `install-pack`, `update-pack` |
| export `content-provider`       | `content:provide` | `info`, `search`, `project`, `versions`, `resolve-url`                                    |
| export `pack-provider`          | `pack:provide`    | `info`, `claims`, `read`, `write`                                                         |
| export `before-content-install` | `content:guard`   | `check`: a [hook](#before-content-install)                                                |
| export `on-content-changed`     | `content:read`    | `handle`: the entry's content changed (add, remove, enable, hold, update, a pack)         |

Each function of `content-install` that downloads waits for its job. `check-updates` answers from the daemon's cache
within its TTL unless `refresh`, and when a plugin calls it, it never starts an auto-update (a person's call may).

## Permissions

| Permission        | Tier         | Scope     | The prompt says                                                                                                                           |
|-------------------|--------------|-----------|-------------------------------------------------------------------------------------------------------------------------------------------|
| `content:read`    | sandboxed    | `entries` | Search content sources and see what the servers and instances you choose have installed                                                   |
| `content:install` | unrestricted | `entries` | Install, remove, update and hold content of the servers and instances you choose, which runs inside the game                              |
| `content:provide` | unrestricted |           | Offer a content source, choosing the files the game runs                                                                                  |
| `pack:provide`    | unrestricted |           | Offer a modpack format, choosing the files an imported pack installs, the memory and JVM settings it asks for, and what an export carries |
| `content:guard`   | sandboxed    | `entries` | Warn or stop content being installed into the servers and instances you choose                                                            |

Installing and removing add and delete code the game runs, and a provider picks the files it runs, so those are
unrestricted. The guard has a permission of its own, so holding `content:read` never lets a plugin block an install.

## Installing

- `add` takes a `project` (optionally pinned by `version`) or a page `url`, never a file of the host; the host resolves
  required dependencies. A `url` that no source recognises is downloaded under **the calling plugin's**
  `network:connect` grant, and with no checksum to hold it to only from a host the plugin lists in `unhashed`; a plugin
  with no such grant installs nothing from a bare URL. A person's bare-URL install is unchanged.
- `install-pack` and `update-pack` take a pack from a project or URL. A server created from a pack needs `eula`, the
  user's own confirmation. `pack-target` is a new entry (`create`) or an existing one.
- `add`, `set-version` and `update` answer the items now installed and one line for each that could not be.

## `before-content-install`

A hook: `check(request)` answers `proceed`, `warn(text)` or `veto(reason)`. It needs `content:guard` and is asked only
about entries in the plugin's scope. It runs **inside the install job, after the host resolved everything it will write
(required dependencies included) and before it writes any of it**, in plugin-id order, 2 s each, and the plugins that
fail, trap, time out or are already in the call chain are skipped. A plugin is therefore never asked about an install it
started itself. The host asks for every caller, a person's included.

`request` is `{ entry, kind, items }`. Each item is a `candidate` of `source`, `project`, `version`, `url`, `filename`
and `installed`: `installed` is `false` for something the entry does not hold yet, and `true` for an item an update or
version change replaces, where `project` and `filename` name the held item and `version` the one it moves to. `source`
and `version` are empty for a local file, and `url` is set only for a direct download. A request names one `kind`.

| Operation                                                      | Asked | Notes                                                                              |
|----------------------------------------------------------------|:-----:|------------------------------------------------------------------------------------|
| add a project, a URL or a file, with its required dependencies | yes   | `installed: false`                                                                 |
| update and set-version                                         | yes   | `installed: true`; once per content kind                                           |
| update a local item from a file                                | yes   | `installed: true`; the one replacing file, with no `source` or `version`           |
| a server's auto-update                                         | yes   | a veto skips that update and nothing else                                          |
| an instance's auto-update at launch                            | yes   | a veto leaves the content as installed and the launch goes ahead                   |
| a modpack installed into an existing entry                     | yes   | `kind` is `modpack`: the first item is the pack, the rest its files                |
| a modpack update, including the one a version change moves     | yes   | the same, with `installed: true`; a veto fails the update before the version moves |
| a modpack that creates a new entry                             | no    | no plugin's scope covers an entry that does not exist yet                          |
| remove, enable, hold                                           | no    |                                                                                    |

`warn` lets the install go ahead and the person sees the plugin's text as a warning. `veto` stops it and the plugins
after it are not asked: the job fails with `hook_vetoed` ([its shape](README.md#using-a-built-in-package)).

## Providing a source

A plugin that exports `content-provider` is asked for its `info()` when it starts: an `id` (offered as
`<plugin>.<id>`), a name, the content kinds and the editions it serves. The host resolves a bare name through the roster
as [Content and modpacks](../architecture/content.md#sources) describes. A function the source does not need answers
`unsupported` and the host does without; a source with no `resolve-url` recognises no page of its own.

- **The plugin never downloads.** The host fetches every file a version names under the plugin's own grant, and checks
  every file name.
- **Images.** A project's `icon-url` and `gallery` images are fetched only under that provider's grant. The desktop's
  image request names the source (`ImageFetchParams.source`, `s=` on the `hestia-image` scheme), and an unknown or
  withdrawn source gets no image. An image outside the plugin's hosts is dropped from the listing too.
- The host sets `source` on every project and version to `<plugin>.<id>`; what the plugin writes there is ignored.

## Providing a pack format

A plugin that exports `pack-provider` names a format (`info`): an `id` (offered as `<plugin>.<id>`), the archive
`members` it reads (a path or a pattern whose `*` stays inside one segment) and the `extension` an export of it is
named, empty if it only reads. The host opens the archive and hands over the text of those members; the plugin answers
`claims` (is this mine), `read` (the pack's name, versions, files, override trees, a manifest to `resolve` through a
source, and its settings) and `write` for an export.

- Every path, URL and override tree the plugin answers is vetted before a byte is copied or fetched. A file's source and
  ids are cleared: identity comes from the content sources, never from the format.
- The `memory` and `jvm-args` the plugin's `read` answers go through the [JVM settings
  allowlist](permissions.md#jvm-settings-the-jvm-scope). What fails it is dropped, and the install reports a
  `PackSettingDropped` warning for each.
- The pack's files are fetched under the plugin's grant.
