# Decisions

The owner's audit trail of non-trivial choices: what was decided, why, and what was rejected. It is not a description of
the system (that is [architecture.md](../architecture.md)) and it is pruned periodically, so an entry that no longer
holds is deleted rather than marked superseded.

Each entry is one file, `NNNN-kebab-title.md`, numbered from `0001` in the order written. Keep it to about 15 lines.

## Entries

| #    | Decision                                                                                   |
|------|--------------------------------------------------------------------------------------------|
| 0001 | [A plugin is signed by its author's key](0001-author-signed-packages.md)                   |
| 0002 | [The plugin kernel is its own crate](0002-kernel-is-its-own-crate.md)                      |
| 0003 | [Typed WIT, one interface per permission, derived grants](0003-typed-wit-derived-grants.md) |
| 0004 | [One network vetting policy](0004-one-network-policy.md)                                   |
| 0005 | [A `sandbox` feature, and the CLI links without it](0005-sandbox-feature-and-cli.md)      |
| 0006 | [Events wait on their own budget](0006-events-wait-on-their-own-budget.md)                 |
| 0007 | [`plugin.grant` is a committed lockfile](0007-grant-lockfile.md)                           |
| 0008 | [Built-in plugins are native code in the same registry](0008-builtins-are-native-plugins.md) |
| 0009 | [The shared Minecraft services are a platform package](0009-game-is-a-platform-package.md) |

## Template

```markdown
# Title, stated as the decision

*Applies to: [Architecture page](../architecture/page.md)*

**Decision.** What is done now, in one or two sentences.

**Why.** The problem or constraint that forced it.

**Rejected.** Each alternative and the reason it lost.
```
