# The Minecraft services shared by servers and instances are a platform package, not a built-in

*Applies to: [The plugin kernel](../architecture/plugins.md#built-in-packages)*

**Decision.** `hestia:game` (flavors, Java runtimes, accounts, processes, and the `flavor-provider` and `java-provider`
extension points) is a package the host provides. It has no built-in: an import of it is always satisfied, it never
blocks or cascades a disable, and `Plugins::new` refuses a built-in that provides it. Its table is part of
`kernel::table()`, so the author tooling derives it like any other.

**Why.** A Fabric flavor serves servers and instances alike, so a flavor provider must depend on neither `servers` nor
`instances`. What the package fronts (Java, accounts, processes) is core and cannot be turned off, so a plugin that
needs it must not be able to lose it.

**Rejected.** Flavors in `hestia:servers` and again in `hestia:instances`: the same extension point twice, and a
provider tied to both plugins. A `game` built-in: it could be disabled, which cascades to servers, instances and
content, for services that are not optional. Folding it into `hestia:kernel`: the kernel's package would carry
Minecraft vocabulary.
