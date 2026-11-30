# A UI module's calls cross as JSON typed by a table generated from the WIT

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** A WIT value crosses as JSON: `u64`/`s64` as decimal strings, `list<u8>` as base64, `option` as `null`,
records as camelCase objects, enums by their kebab-case name, `variant` and `result` as `{ tag, val? }`. One table, written from the WIT by
`crates/kernel/tests/wire.rs` (`scripts/gen-wire.sh`), lists the types, functions and `on-*` topics; `kernel::wire`
converts between it and serde's shape of the bindings, which derive `Serialize` and `Deserialize`. The daemon dispatches
with a generated `match` arm per function that calls the bindings' `Host` method, types inferred from the signature. The
TypeScript codec and client come from the same table. A function is `@long` (a WIT doc line) when its adapter takes
`State::link_long`, the only link that can `run_job`.

**Why.** serde's default encoding is neither number-safe in JavaScript (a `u64` above 2^53 corrupts silently) nor
`{ tag, val }`. A table read from the WIT cannot drift from it. The WIT does not say that an adapter waits, and the
snapshot hash strips comments, so the kernel test is the tag's only guard.

**Rejected.** JSON numbers for 64-bit integers: lossy. `jco` as the codegen: the daemon would still need a dispatch. A
hand-written dispatch and client: they drift from the WIT. Python reading the WIT text: `use` aliases and variants need
a real parser. Inferring `@long` from the adapters: the table is the one artifact both generators read, so the tag sits
in the WIT. `option<option<T>>`, resources, flags, streams, futures: refused by the generator.
