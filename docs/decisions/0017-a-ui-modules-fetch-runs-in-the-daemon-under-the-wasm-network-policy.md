# A UI module's `fetch` runs in the daemon under the WASM network policy

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** `plugin.ui.fetch` makes the request in the daemon, as the plugin, through the one function `wasi:http`
uses (`runtime/exchange.rs`): the hosts of the plugin's `network:connect` grant over https, no IP literal or credentials
in the URL, a resolver that refuses non-public addresses, no cookie jar and a 30 s limit, with a redirect answered as it
is. It takes a slot of the plugin's long-call pool (2, outside the 8) and a token of its 50 calls a second, and answers
`busy` over either. A refusal is `denied("network:connect")`, offline is `offline`, a failed request `upstream`. The
request body is capped at 256 KiB like any argument, and the answer at 10 MiB, not `wasi:http`'s 32 MiB, because it
crosses the socket as base64 in one frame of at most 16 MiB. `fetch` in `@hestia/ui` is the web API over it
(`new Request(input, init)`, any status resolves, a failure rejects with a `HestiaError`) and follows a redirect itself,
each hop a request of its own that the daemon vets again; `Authorization` is dropped when a hop changes origin. The log
names the plugin, sizes, status and duration, never the URL, headers or bodies.

**Why.** The frame's CSP is `connect-src 'none'` and a module never touches the network. Going through the daemon keeps
one policy for WASM and UI, so the grant holds on every path and a test of the policy covers both.

**Rejected.** Opening `connect-src` in the frame per plugin: the policy would live in the webview, the resolver check
could not run and a compromised frame would reach the network. A second policy for UI requests: the two would drift.
Following redirects in the daemon: `wasi:http` leaves them to the caller, and one function serves both. Raising the
frame limit to carry 32 MiB: a transport constant for every channel, for one caller. Streaming the answer: no streaming
channel exists, and a module that needs a larger file asks its WASM to `download` it.
