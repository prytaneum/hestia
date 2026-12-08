# A UI module calls what the package tables do not keep for WASM

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** The UI interface list is derived, never written: every imported interface of a package table that is not
marked WASM-only (`log` and `progress` join `secrets`, `programs`, `ipc`, `download`, `data`, `jobs` and
`wasi:http/types`), with its functions, plus each topic. `crates/kernel/tests/wire.rs` writes it from the WIT as
`src/wire/ui.json`, the daemon's dispatch (`src/api/dispatch.rs`, one arm per function calling the bindings' `Host`
method) and `@hestia/ui/api/*`, and fails when any of them is stale or a function has no bindings path.
`plugin.ui.call` answers `denied` for an interface outside the list, and for one inside it whose permission the plugin
lacks (the interface's own table row, the one a WASM import asks for); it runs as the plugin on the adapter and router
gate a WASM import has, with the `timeout` its table row carries as its wait (the contracts its adapter calls, or an
hour for a `@long` function), which the generator reads from the adapters and the contracts. A plugin's own refusal is
data in the reply (`PluginUiReply.error`, the `plugin-error` case), not an `ErrorInfo`. A request about an entry is made
through `useRequest()`, a hook bound to the view that calls it, because one frame draws several views and a plain
function cannot tell which asked; the host maps the view's root to the entry it drew.

**Why.** One table says what a WASM plugin may not do, so the list a module may do cannot drift from it, and the
generated client and the dispatch cannot disagree about a function. A refusal is the module's `HestiaError`; making each
case an `ErrorInfo` would translate it twice for nothing.

**Rejected.** A hand-kept allowlist: it drifts from the tables. A UI mark in each WIT interface: the snapshot hash
would change for a host policy. Exposing `log` and `progress`: a module has the console and no job. A variant of
`ErrorInfo` per plugin-error case: the front-end would localise what only the module reads. A dispatch written by hand:
a new function would be callable from WASM and silently missing from the UI.
