# Plugin UI is remote rendering, with our own React bindings

*Applies to: [The UI package](../architecture/frontends.md#the-ui-package)*

**Decision.** A plugin's UI is code in a sandbox that describes a tree of allowlisted elements; the desktop validates
the tree against the element's schema and draws it with Hestia's own components. Elements are Remote DOM custom elements
(`@remote-dom/core`, pinned `1.12.1`) with plain-data properties and one detail object per event, defined once in
`@hestia/ui` and imported by both sides. The React bindings are ours (`src/module/elements.tsx`), not `@remote-dom/react`.

**Why.** The module never touches the app's DOM, so the grant holds on every call, the look is native and an accessible
name is required by the schema instead of hoped for. `@remote-dom/react@1.2.3` peers React 17 and 18 and pulls
`@types/react` 18, while the desktop and authors are on React 19. React 19 keeps the case that derives an event name
(`onRowAction` becomes `RowAction`) and routes the names it knows (`onChange`, `onInput`, `onSelect`, `onClose`,
`onCopy`) through its delegated events, so the wrapper strips the handlers, attaches them to the element and keeps one
stable listener per event.

**Rejected.** In-process modules: the grant cannot be enforced. A visible iframe per page: a foreign look and a full
phishing surface. `@remote-dom/react` behind an override: it would force React 18 types into every author's project and
track a package that is not on our React line. A schema library such as `zod` in the schemas: it would ship in every
plugin bundle against its size budget, for what a small combinator set covers. A positional event payload
(`onRowAction(action, key)`): Remote DOM's dispatch carries only its first argument across as the event's `detail`, so
an event has one detail object.
