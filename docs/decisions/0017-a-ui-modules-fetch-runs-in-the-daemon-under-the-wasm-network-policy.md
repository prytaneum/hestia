# A UI module's `fetch` runs in the daemon under the WASM network policy

*Applies to: [The plugin kernel](../architecture/plugins.md)*

**Decision.** `plugin.ui.fetch` makes the request in the daemon, as the plugin, through the one function `wasi:http`
uses (`runtime/exchange.rs`): the hosts of the plugin's `network:connect` grant over https, no IP literal or credentials
in the URL, no forbidden header (`Host`, `Connection`, `Transfer-Encoding`, ...), a resolver that refuses non-public
addresses, no cookie jar and 30 s, with a redirect answered as it is. A bundle asks for it by listing
`wasi:http/outgoing-handler` in `hestia.json`, which derives `network:connect` with the manifest's hosts, so a plugin
with no component can fetch. It takes a slot of the long-call pool (2, outside the 8) and a token of the 50 calls a
second, else `busy`. A refusal is `denied("network:connect")`, offline `offline`, a failed request `upstream`. The body
is capped at 256 KiB like any argument and the answer at 10 MiB (not `wasi:http`'s 32 MiB): it crosses the socket as
base64 in one frame of at most 16 MiB. `fetch` in `@hestia/ui` is the web API over it; it follows redirects itself, one
request per hop, drops `Authorization` when a hop changes origin, and rejects at once when its signal aborts. The log
names the plugin, sizes, status, duration and the kind of a refusal, never a URL, host, header or body.

**Why.** The frame's CSP is `connect-src 'none'`. Going through the daemon keeps one policy for WASM and UI, so one test
of it covers both.

**Rejected.** Opening `connect-src` per plugin: the policy would live in the webview. A second policy for UI requests:
the two would drift. Following redirects in the daemon: `wasi:http` leaves them to the caller. A 32 MiB answer: a
transport constant for every channel, for one caller. Streaming: no streaming channel exists; a larger file is a
`download` of the plugin's WASM.
