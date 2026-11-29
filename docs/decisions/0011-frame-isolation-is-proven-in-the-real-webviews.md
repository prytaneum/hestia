# A plugin frame's isolation is proven by driving the real webviews

*Applies to: [Front-ends](../architecture/frontends.md)*

**Decision.** A CI job of its own (`isolation` in `ci.yml`, `ubuntu-latest` and `windows-latest`, each from the release
origin and the dev page) drives the real desktop binary through `tauri-driver`. The binary is built with the
`isolation` feature, which adds a bare fixture frame, its `hestia-fixture` scheme and a `canary` command; the harness is
`crates/desktop/isolation/`. A sandboxed (`allow-scripts`) frame under the design's CSP must have an opaque origin, no
`__TAURI_INTERNALS__`, no network (a loopback server counts any hit) and no way to run `canary` (Tauri IPC, the webview
message channel, `ipc:` with `Origin: null`, each counted by the command), and a blob worker must start in it. A run
with the CSP relaxed proves the `ipc:` refusal is the app's, and a run with `allow-same-origin` proves the harness
notices an escape. The feature cannot be built in release (`compile_error!`), and no script or packaging step enables it.

**Why.** CVE-2024-35222 was an iframe reaching IPC, and WebView2 and WebKitGTK differ on blob workers in an opaque origin
and on custom schemes loaded from the dev page. jsdom runs neither, so only a real webview can tell, and it has to run
before `frame-host` builds on the design.

**Rejected.** A WebDriver-free check on one webview: the two engines are the risk. Testing inside `cargo test`: it needs a
display and a driver, and the suite must stay fast. A fixture behind a runtime flag or a debug-only path: a flag can
ship, a feature refused in release cannot. Widening the shipped CSP for the fixture: `config.ts` derives the widened
`frame-src` from `tauri.conf.json` at build time instead, so nothing test-only reaches the shipped config.

## CSP findings

The frame CSP is the design's: `default-src 'none'; script-src 'nonce-<n>'; worker-src blob:; connect-src 'none';
frame-src 'none'; form-action 'none'; base-uri 'none'`, so `style-src` and `img-src` fall to `'none'`. Each probe runs in
the frame and in its blob worker; the job summary and the `isolation-<os>-<origin>.json` artifact list, per webview,
what threw and which directive was violated.

Seen in Chromium (the fixture's scripts served over http with the same header; WebView2 shares the engine):

| Probe | Result |
|-------|--------|
| `eval`, `new Function` (frame, worker) | refused, `script-src` |
| `import()` of a blob in the worker | refused, `script-src-elem`: the entry stays one file |
| `setAttribute('style')`, a `<style>` element | refused, `style-src-attr`, `style-src-elem` |
| `element.style.x = …` (CSSOM) | allowed |
| an `Image` from `data:` | refused, `img-src` |
| a blob worker from an opaque-origin frame | starts |

Open after merge: the same table on WebKitGTK and WebView2 from the job; and the DOM polyfill, which is not in the fixture
because its package is confirmed by another task. When it is, install it in `worker.js`, build a tree with an inline
style and an image, and record the violated directives. The worker has no DOM, so none is expected; a polyfill that needs
`eval` or `new Function` (the only thing here that would need a directive, `'unsafe-eval'`) is rejected or patched, not
allowed. Any other directive is added to the frame CSP with its reason in this record.

The `ipc:` check lends the frame the invoke key and headers of a real IPC call when the page's `fetch` exposes them
(`ipcWithValidKey` in the artifact); without them the refusal could be the missing key, not the origin.
