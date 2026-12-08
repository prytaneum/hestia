# A package signs its UI bundle and may carry no component

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** The members under `ui/`, `assets/` and `messages/` are one digest in the signed statement and in the
approved digest, and `plugin.wasm` is optional: a package needs `ui/hestia.json` when it has none, and signs `-` for the
missing component as it does for a missing icon. `ui/hestia.json` is a Rust type in the kernel with a `schemaVersion`;
with no component the grant derives from it, with both from the union of the two shapes, one approval and one `api`.
The manifest's pages, widgets and handler actions must match what `hestia.json` registers, in both directions. The
message catalogue is `messages/<locale>.json`, in the bundle, read by the daemon for `messages.text` in the locale
`plugin.run` carries, else the manifest's `default_locale`. The locale is matched by RFC 4647 lookup, ignoring case:
the exact tag, then the tag with its last subtag dropped one at a time (`de-DE` finds `de`), then `default_locale`,
then the key. `hestia.json` may list only interfaces the package tables say a UI module can call: not an unknown one,
an export (hook, provider) or a WASM-only import (`secrets`, `programs`, `ipc`, `download`, `data`, `jobs` and
`wasi:http/types`), so a UI-only plugin never asks for a permission its code cannot use. A module asks for `fetch` by
listing `wasi:http/outgoing-handler` under its `wasi:http` package, which derives `network:connect` with the manifest's
hosts as a component's import does. The tables carry that mark and `crates/kernel/tests/wit.rs` checks their exports
against the WIT. A package with no component answers `plugin.run` with `unsupported`.

**Why.** A bundle outside the signature is code the author never vouched for, and two grants for one plugin are two
approvals for one set of code. The reader of `hestia.json` owns its format, so the tool that writes it cannot drift.
A call that runs in the daemon has no locale of its own; the front-end that started it does. The front-ends send what
the platform has (`de-DE`, `pt-BR`), and a plugin ships the languages it has translated (`de`), so an exact-only match
would never show a plugin's German to a German user.

**Rejected.** An unsigned bundle: it is code nobody vouched for. A separate UI package: a second signature and a second
approval for one plugin. A stub component for a UI-only plugin: it would compile and link code that does nothing, and
turn a missing component into a runtime error. Separate grants for the component and the bundle: the user would approve
one plugin twice, and the halves could drift apart. Defining the file in the Vite plugin and reading it by convention:
the format would live in the tool that writes it, and a reader could not refuse what it did not define. A catalogue
under `ui/`, which a WASM-only plugin could not ship. A daemon-wide or OS locale: one process serves several front-ends
in different languages. Telling hooks and WASM-only imports apart by name: a rename would let one through, where a
table row is checked against the WIT. An exact-tag-only locale match: it fails on every regional tag. Matching on the
language alone (dropping the region first): it would never let a plugin ship `pt-BR` apart from `pt`.
