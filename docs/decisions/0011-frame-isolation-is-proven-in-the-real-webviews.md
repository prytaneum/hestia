# A plugin frame's isolation is proven by driving the real webviews

*Applies to: [Front-ends](../architecture/frontends.md#plugin-frame-isolation)*

**Decision.** A workflow of its own (`isolation.yml`: `ubuntu-latest` and `windows-latest`, each from the release origin
and the dev page) drives the real desktop binary through `tauri-driver`. The binary is built with an `isolation` feature
that adds a probe to the real `hestia-plugin` frame of a fixture plugin and a `canary` command; it cannot be built in
release (`compile_error!`) and no script enables it. A sandboxed frame and its worker without the invoke key must have an
opaque origin, no `__TAURI_INTERNALS__`, no network and no way to run `canary`; a trusted-page control shows the count
can rise. What a frame can do with a lent key is recorded, not gated
([the mechanism](../architecture/frontends.md#plugin-frame-isolation)).

**Why.** CVE-2024-35222 was an iframe reaching IPC, and WebView2 and WebKitGTK differ on blob workers in an opaque
origin and on custom schemes loaded from the dev page. jsdom runs neither, so only a real webview can tell, and it has
to run before `frame-host` builds on the design.

**Rejected.** A check on one webview: the two engines are the risk. A test inside `cargo test`: it needs a display and
a driver, and the suite stays fast. A runtime flag or debug-only path for the fixture: a flag can ship, a feature
refused in release cannot. A job in `ci.yml`: four desktop builds per push, and the release gate reuses that file.
