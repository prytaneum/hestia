# The manifest

*[← Writing a plugin](README.md)*

`plugin.toml` holds what the component cannot say about itself. Permissions and exports are never declared here: Hestia
reads them from the component's imports and exports (and from `ui/hestia.json` for a UI module), so the manifest cannot
ask for less or more than the code uses. What the plugin offers the user (commands, schedules, pages, actions and widgets) is declared here, so Hestia lists it
without starting any code. Keys it does not know are an error.

```toml
id = "tidy"
name = "Tidy"
version = "0.1.0"
api = "0.1.0"

[permissions."network:connect"]
hosts = ["api.example.com", "*.cdn.example.com"]
unhashed = ["api.example.com"]

[permissions."process:spawn"]
programs = [
    { path = "/usr/bin/rsync", args = ["-a", "--delete"], os = "linux" },
    { path = 'C:\Tools\robocopy.exe', args = ["/MIR"], os = "windows" },
]

[permissions."ipc:connect"]
endpoints = ["/run/tidy.sock", '\\.\pipe\tidy']

[permissions.secrets]
optional = true

[[commands]]
name = "clean"
summary = "Delete old files"
args = [{ name = "keep", kind = "integer", required = true }, { name = "dry-run", kind = "boolean" }]

[[schedules]]
id = "nightly"
every = "1d"

[[contributes.actions]]
id = "clean"
title = "Clean now"
target = "library"
command = "clean"

[dependencies]
other-plugin = "^1.2"
```

## Identity

| Key              | Rule                                                                                            |
|------------------|-------------------------------------------------------------------------------------------------|
| `id`             | 1-64 lowercase letters, digits or `-`, not starting with `-`, not a Windows device name (`con`) |
| `name`           | 1-64 characters, no control or direction characters                                             |
| `version`        | 1-32 letters, digits or `.+-`; the update check compares it                                     |
| `api`            | optional: the `hestia:kernel` version it was built against; `pack` writes it                    |
| `summary`        | optional: 1-200 characters on one line, no control or direction characters                      |
| `icon`           | optional: a PNG or WebP of the project, as a relative path such as `art/icon.png`               |
| `readme`         | optional: a Markdown file about the project, as a relative path such as `README.md`             |
| `default_locale` | optional, default `en`: a BCP 47 tag, the [catalogue](#the-message-catalogue) fallback          |
| `ui_entry`       | optional, default `ui/index.js`: the UI module's entry, a path in the [bundle](#the-bundle)     |

An `id` is one namespace with the built-in plugins, and it may not equal a `hestia` command (`server`, `plugin`, ...),
so `hestia <id> <command>` is never ambiguous, nor a route of the plugin manager (`installed`, `catalogue`, `updates`,
`repositories`), since a plugin's pages live under `/plugins/<id>/`. If `api` is set it must be the version the component
imports and the `hestia:kernel` version `ui/hestia.json` was built against; without it only those are compared with each
other.

## The bundle

A package may carry `ui/`, `assets/` and `messages/` beside the component, and `plugin.wasm` may be left out when
`ui/hestia.json` is there. A package needs `plugin.toml`, `plugin.minisig` and at least one of `plugin.wasm` and
`ui/hestia.json`.

- **The members** are plain names under the three folders (no `..`, no root, no `\`, no link, no Windows 8.3 alias such
  as `hestia~1.jso`, no name that differs from another only in case as NTFS folds it), at most 256 of them and 4 MiB
  unpacked. The signature and the approved digest cover every one, so a changed, added or removed file is a different
  release. A project folder holding `ui/`, `assets/` or `messages/` is read whole by a developer install; `ui/` is where
  a UI module's build writes its entry and `hestia.json` (git-ignored), so keep `node_modules` and other build output
  out of all three.
- **`ui/hestia.json`** says what a UI module was built against and registers. It carries a `schemaVersion`, and a key it
  does not know is an error.

  | Field           | Content                                                                                      |
  |-----------------|----------------------------------------------------------------------------------------------|
  | `ui`            | the `@hestia/ui` element-schema version, `0.y.z`                                             |
  | `packages`      | WIT package to version; always holds `hestia:kernel`, which is the manifest `api`            |
  | `interfaces`    | the interfaces the module imports, `<package>/<interface>`; never a WASM-only one            |
  | `topics`        | the `on-` interfaces it subscribes to, `<package>/on-<name>`                                 |
  | `contributions` | the ids it registers: `pages` as `{ nav, entry, detail }`, `actions` and `widgets`           |
  | `frame`         | optional, `true` when the module shows `assets/` pages in a `Frame`; derives `ui:frame`      |

- **The entry** is the script a UI module's frame runs: `ui/index.js`, or the `ui_entry` of `plugin.toml`. It is a
  relative path of plain names to a `.js` file under `ui/` or `assets/` (no `..`, root, drive or `\`). A package with a
  `hestia.json` is refused unless the bundle holds that file as UTF-8 text, and so is one that names a `ui_entry` with no
  `hestia.json`.
- **The grant** of a package with no component comes from `interfaces` and `topics` alone; with both, from the union of
  the component's imports and exports and the module's, in one grant and one approval. `api` must be the same in the
  component, the manifest and `hestia.json`.
- **What `interfaces` may list.** Only an interface Hestia provides that a UI module can call. The package tables mark
  the rest, and the package is refused for each: an unknown interface, a hook or a provider (exports only WASM code
  implements), a topic (list it in `topics`), and the WASM-only imports `hestia:kernel/secrets`, `programs`, `ipc`,
  `download`, `data`, `jobs` and `badge`, which stay behind `request` and `run`, and `wasi:http/types`. The Vite plugin
  lists `wasi:http/outgoing-handler` (with `wasi:http` in `packages`) when the module uses `fetch` or draws an `Image`,
  which derives `network:connect` with the hosts of `plugin.toml`, and each interface and topic whose functions the
  built module keeps: one it imports but never calls is not listed, so it asks for nothing. `topics` lists only `on-`
  topics.
- **Frame pages.** A `.html` file under `assets/` is a page for a `Frame`. A package that holds one needs `"frame": true`
  in `hestia.json`, and `frame` needs a page: either mismatch is refused, so the permission and the pages cannot
  disagree. `frame` is not listed in `interfaces`, and the Vite plugin writes it when the built module keeps `Frame`
  and a page exists. A name under `assets/` that the host could not serve (parts of letters, digits, `_`, `-`, `.`, none
  starting with `.`) is refused. See [`ui:frame`](permissions.md#pages-of-your-own-uiframe).
- **Served contributions.** Every page, widget and action with no `command` the manifest declares must be registered in
  `hestia.json` under the same slot, and every registration there must be declared. An action with a `command` needs a
  component, so it is refused in a package without one.
- **No component** means no command, schedule or `request`: `plugin.run` answers `unsupported` (the plugin has no
  component).

## The message catalogue

`messages/<locale>.json` is a flat object of key to template, `{name}` substituted as `messages.text` does, with a BCP 47
tag for a file name. A package with any `messages/` file must hold `messages/<default_locale>.json`. A plugin's text is
read in the locale of the front-end that started the call (`hestia` fills it from `LC_ALL`, `LC_MESSAGES` or `LANG`, the
desktop from its language), else in `default_locale` (a schedule or an event has no front-end). The match is RFC 4647
lookup, ignoring case: the exact tag, then the tag with its last subtag dropped, one at a time (`de-DE` finds
`de.json`), then `default_locale`, then the key. A key missing from a file is looked up in the next one.

## The icon

`icon` is a path inside the project: plain names joined by `/`, at most 255 bytes, ending `.png` or `.webp`, with no
`..`, no root, no drive and no `\`. The file is read as a regular file (a link anywhere on the path is refused) and
checked by its header, never decoded: a PNG or a WebP (not animated), square, 32 to 512 pixels a side, at most 256 KiB.
Its extension must match what the file is. `pack` stores it in the package as `icon.png` or `icon.webp` whatever the
manifest calls it, and the author's signature covers it. It grants nothing, so it is not part of what the user
approves.

## The readme

`readme` follows the same path rules, ending `.md`. The file is UTF-8 text of at most 64 KiB, read as a regular file with
no link on its path. `pack` stores it in the package as `README.md`, the author's signature covers it, and the desktop
app shows it on the plugin's page (`hestia plugin readme <id>` prints it). It is rendered as untrusted Markdown: no
HTML runs, and a remote image loads only through Hestia's image fetcher. Like the icon, it grants nothing.

## Permission scopes

A `[permissions."<name>"]` table gives the scope of a permission that takes one. A scope for a permission the component
does not use, or a missing scope for one it does, is an error, and so is `optional` on a permission that cannot be
declined (`ipc:connect`, and `network:connect` for a plugin that imports `wasi:http`). See [Permissions](permissions.md)
for what each means.

| Key         | For                                                                                                                     |
|-------------|-------------------------------------------------------------------------------------------------------------------------|
| `optional`  | a permission the component needs and whose interfaces can answer `denied`; the user may decline it                      |
| `hosts`     | `network:connect`: exact names or `*.domain` (one label)                                                                |
| `unhashed`  | `network:connect`: the `hosts` allowed to serve a download with no checksum                                             |
| `endpoints` | `ipc:connect`: exact unix socket paths or Windows pipe names                                                            |
| `programs`  | `process:spawn`: `{ path, args, os, wrapper }` invocations; `wrapper = true` lets a launch hook run the game through it |
| `paths`     | `servers:files-read`, `servers:files`: what to list, read or change under a [server's files](servers.md)                |
| `jvm`       | a launch hook's JVM settings, from the [allowlist](permissions.md#jvm-settings-the-jvm-scope)                           |

Each list holds at most 64 values of at most 255 characters, a program at most 32 arguments. Everything shown in the
prompt must be plain text: control, zero-width and direction characters are refused.

## Commands and schedules

`[[commands]]` and `[[schedules]]` are covered in [Running work](commands.md). At most 32 commands (each with at most 16
arguments) and 8 schedules. Names are 1-32 lowercase letters, digits or `-`. No command is named `help` and no argument
`help` or `version`, which the CLI's parser keeps.

## Contributions

`[[contributes.pages]]`, `[[contributes.actions]]` and `[[contributes.widgets]]` say where the plugin shows up in the
desktop app. They grant nothing. Each has an `id` (1-32 lowercase letters, digits or `-`, unique among its kind) and a
`title` of 1-64 plain characters; at most 16 pages, 32 actions and 8 widgets.

| Point          | Keys                                                | Appears                                       |
|----------------|-----------------------------------------------------|-----------------------------------------------|
| Page, `nav`    | `slot = "nav"`                                      | a sidebar item opening `/plugins/<id>/<page>` |
| Page, `entry`  | `slot = "entry"`, `kind = "server"` or `"instance"` | a tab on a server or instance                 |
| Page, `detail` | `slot = "detail"`                                   | a section at the end of the plugin's own page |
| Action         | `target`, optional `icon`, optional `command`       | a button on an entry or the library           |
| Widget         | `target`                                            | a card on the library or an entry overview    |

`kind` is given exactly when the slot is `entry`. `target` is `library`, `server` or `instance`. An action's `icon` is a
plain name (lowercase letters, digits or `-`). An action's `command` must be one the manifest declares in
`[[commands]]`, which in turn needs the component to export `hestia:kernel/commands`; an action with no `command` is
served by a module of the plugin's own. An action's `icon` is drawn when Hestia knows the name (`check`, `copy`,
`delete`, `download`, `edit`, `folder`, `info`, `link`, `play`, `plus`, `power`, `refresh`, `search`, `settings`, `stop`,
`upload`, `warning`) and otherwise omitted.

The desktop shows a point on an entry only for an entry inside the plugin's [entries scope](permissions.md), never
while the plugin or the entry's built-in (`servers`, `instances`) is off. A module is started when the user first opens
one of its points: a sidebar page or an entry tab when it opens, a widget when the user activates it. A widget the user
marks "Keep live" starts with the app. At most 6 plugins run at a time; a point that cannot get a slot says so rather
than closing a page in view.

### Badges

A plugin marks one of its `nav` pages in the sidebar with `badge::set_badge(page, badge)`: `Badge::Dot`, or
`Badge::Count(n)` shown as `99+` above 99. `None` or a count of zero clears it. The call needs no permission and spends
a notice of the plugin's budget, so it answers `busy` past five a call or the plugin's ten across its calls. `page` must
be a page the manifest declares with `slot = "nav"`, else the call answers `invalid`. `hestia:kernel/badge` is
WASM-only, so only component code can call it (a command, an event, a schedule or a `request` handler); a UI module
cannot list it, and a plugin with no component cannot badge.

The daemon keeps the badges in `plugins/<id>/badges.json`, so the sidebar shows them at launch with no module running
and they survive restarts. Disabling the plugin clears them and removing it deletes them. An update keeps the badges of
the pages the new manifest still declares as `nav` and clears the rest. A change publishes `changed` for `badges`.
`plugin.badges` lists them.

## Dependencies

`[dependencies]` names other plugins, built-ins included, as `id = "^1.2"` (caret ranges only, at most 16, never the
plugin itself). They are for a plugin whose contribution is needed but whose API it does not call. A package a component
imports is a requirement on its provider without any declaration. At install, Hestia resolves both before running any
code: each dependency must be installed, enabled and at an accepted version, or be listed by an added repository, which
then joins the plan. A cycle, a chain over 8, or a plan of more than 32 plugins is refused. One prompt shows every
plugin the install would bring with its signer and grant.

## Limits

The manifest is read as a regular file of at most 64 KiB, `plugin.wasm` of at most 64 MiB and the bundle of at most 4 MiB
unpacked in at most 256 members.
