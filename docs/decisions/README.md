# Decisions

The owner's audit trail of non-trivial choices: what was decided, why, and what was rejected. It is not a description of
the system (that is [architecture.md](../architecture.md)) and it is pruned periodically, so an entry that no longer
holds is deleted rather than marked superseded.

Each entry is one file, `NNNN-kebab-title.md`, numbered from `0001` in the order written. Keep it to about 15 lines.

## Template

```markdown
# Title, stated as the decision

*Applies to: [Architecture page](../architecture/page.md)*

**Decision.** What is done now, in one or two sentences.

**Why.** The problem or constraint that forced it.

**Rejected.** Each alternative and the reason it lost.
```

## Entries

- [0011](0011-frame-isolation-is-proven-in-the-real-webviews.md): A plugin frame's isolation is proven by driving the real webviews
