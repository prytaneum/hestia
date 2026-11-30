# The module runs in a worker inside a hidden frame

*Applies to: [The UI package](../architecture/frontends.md#the-ui-package)*

**Decision.** Each plugin's module runs as a blob worker, started by a bootstrap inside a sandboxed frame. The host
transfers two ports through the one window `init` it sends: a control port to the bootstrap (`start`, `terminate`) and,
inside `start`, a bridge port the bootstrap hands straight to the worker. The worker answers `ping` on the bridge; the
bootstrap terminates the worker when told on control. The entry is one self-contained file carrying its own
`@remote-dom/core/polyfill`, loaded before `react-dom` with two stand-ins (`Element.prototype.style`, read when
`react-dom` loads, and `HTMLIFrameElement`, read when it commits) that the polyfill lacks.

**Why.** The frame gives the opaque origin and the CSP; the worker keeps a busy module off the thread that can kill it.
A looping worker cannot answer, but the bootstrap shares no thread with it, so termination needs no cooperation. Keeping
bridge traffic off the bootstrap's thread means a mutation batch is one hop to the host.

**Rejected.** Running the module in the frame's thread: a loop would freeze the frame that must stop it. Relaying every
message through the bootstrap: a second copy of each batch for nothing. Window messages after `init`: an opaque origin
reports `null`, so only a port identifies the sender. Rendering through `react-reconciler` instead of `react-dom` on the
polyfill: it avoids the stand-ins but replaces the DOM the polyfill exists to provide.
