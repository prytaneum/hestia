# A package signs its UI bundle and may carry no component

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** The members under `ui/`, `assets/` and `messages/` are one digest in the signed statement and in the
approved digest, and `plugin.wasm` is optional: a package needs `ui/hestia.json` when it has none, and signs `-` for the
missing component as it does for a missing icon. `ui/hestia.json` is a Rust type in the kernel with a `schemaVersion`;
with no component the grant derives from it, with both from the union of the two shapes, one approval and one `api`.
The manifest's pages, widgets and handler actions must match what `hestia.json` registers, in both directions. The
message catalogue is `messages/<locale>.json`, in the bundle, read by the daemon for `messages.text` in the locale
`plugin.run` carries, else the manifest's `default_locale`.

**Why.** A bundle outside the signature is code the author never vouched for, and two grants for one plugin are two
approvals for one set of code. The reader of `hestia.json` owns its format, so the tool that writes it cannot drift.
A call that runs in the daemon has no locale of its own; the front-end that started it does.

**Rejected.** An unsigned bundle, a separate UI package and a stub component for a UI-only plugin. Separate grants for
the component and the bundle. Defining the file in the Vite plugin and reading it by convention. A catalogue under
`ui/`, which a WASM-only plugin could not ship. A daemon-wide or OS locale.
