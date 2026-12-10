# The plugin kernel has its own crates, below the engine

*Applies to: [The plugin kernel](../architecture/plugins.md#the-two-crates)*

**Decision.** The plugin rules live in `crates/kernel`, which depends on `proto` and `common` only; what runs a plugin
lives in `crates/host`, which adds `kernel` to those. `engine` depends on both (built-ins implement `host::Builtin`,
core downloads use `host::vetting`), and so does `daemon`. A plugin's call reaches the launcher through the `HostCalls`
trait, which the daemon implements by routing through its own router.

**Why.** The compiler then enforces the boundary the way it already does for `engine`: no plugin call can reach launcher
logic except through the router, where entry guards, scopes and the call chain apply. wasmtime compiles in one crate.

**Rejected.** A module inside `engine`: the sandbox would sit beside launcher logic and the boundary would be a
convention. A host that depends on `engine`: it could call launcher code directly, skipping the router's gates.
