# The plugin runtime is its own crate, `host`, and the CLI does not link it

*Applies to: [The plugin kernel](../architecture/plugins.md#the-two-crates)*

**Decision.** `kernel` holds what reads and judges a package: the manifest, the component shape, the grant and every
permission table, the version gates, the `.hplugin` and index formats and the destination rules. `host` holds what runs
one: the registry, `Builtin`, the sandbox, the package APIs, installs and the vetted HTTP client. `host` depends on
`kernel`; `cli` depends on `kernel` only.

**Why.** The author tooling must apply the host's own rules, work with no daemon running and not carry wasmtime. A crate
boundary lets cargo enforce that in every build.

**Rejected.** A default `sandbox` feature on one crate: cargo unifies features within one invocation, so any build with
the daemon put wasmtime back into `hestia`, and every module needed gates. Routing the tooling through the daemon:
checking a file would need a running daemon. A second implementation of the rules in `cli`: it would drift.
