# A UI module's calls cross as JSON typed by a table generated from the WIT

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** A WIT value crosses as JSON: `u64` and `s64` as canonical decimal strings, `list<u8>` as padded base64,
`option` as `null`, records as camelCase objects, enums as their kebab-case name, `variant` and `result` as
`{ tag, val? }`; a function's `result<T, plugin-error>` is `T` or the thrown error. One table, written by the
generator from the WIT with `wit-parser` (`crates/kernel/tests/wire.rs`, `scripts/gen-wire.sh`), lists the named types,
the callable functions and the topics. `kernel::wire` converts a value between this shape and serde's own shape of the
generated bindings (the sandbox derives `Serialize` and `Deserialize` on them); the TypeScript codec and client are
generated from the same table. A function is long (`@long`, a line of its WIT doc comment) when its adapter waits on
`run_job`; a kernel test ties the tag to the adapters.

**Why.** serde's default encoding of the bindings is neither a JavaScript number-safe nor a `{ tag, val }` shape, and a
JSON number is a double: a `u64` above 2^53 would corrupt silently. A table read from the WIT cannot drift from it, and
both ends interpret the same file against shared test vectors. The WIT does not say that an adapter waits for a job, so
the tag needs a source the generator reads and a test that keeps it true (the snapshot hash strips comments).

**Rejected.** JSON numbers for 64-bit integers: lossy in JavaScript. `bigint` in JSON: not JSON. A byte array of
numbers: four times the size. `jco` as the codegen: the value mapping is its own and the daemon would still need a
dispatch. A hand-written dispatch and client: they drift from the WIT. Python reading the WIT text: `use` aliases and
variants need a real parser. Inferring `@long` from the adapters at generation time: the generator reads WIT, not Rust.
`option<option<T>>`, resources, flags, streams and futures: not carried; the generator refuses them.
