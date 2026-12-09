# Testing and `dev`

*[← Writing a plugin](README.md)*

A mistake that the install would refuse should fail in a unit test, in `check` or in `dev`, never in front of a user.

## The mock host

On a native build, the SDK's `hestia::mock` answers every `hestia:kernel` import from memory, so `cargo test` runs the
plugin's own code with no daemon and no WebAssembly. It checks each call against a grant the test sets, so a missing
permission or scope fails in the test with the same `Error::Denied("<permission>")` the host answers:

```rust
use hestia::mock::{self, Scope};

#[test]
fn fetching_without_the_permission_is_denied() {
    mock::reset();
    assert!(matches!(
        hestia::download::fetch("https://example.com/a", "a.bin", None),
        Err(hestia::Error::Denied(permission)) if permission == "network:connect"
    ));

    mock::grant(
        &["network:connect"],
        Scope { hosts: vec!["example.com".into()], unhashed: vec!["example.com".into()], ..Scope::default() },
    );
    assert!(hestia::download::fetch("https://example.com/a", "a.bin", None).is_ok());
    assert!(mock::calls().contains(&"hestia:kernel/download#fetch".to_owned()));
}
```

| Function                        | Does                                                                   |
|---------------------------------|------------------------------------------------------------------------|
| `mock::grant(&[names], scope)`  | sets the permissions held and the `Scope` (hosts, programs, endpoints) |
| `mock::entries(scope)`          | sets what `permissions::entries()` answers                             |
| `mock::confirm(bool)`           | what `notify::confirm` answers; declined by default                    |
| `mock::cancel(bool)`            | what `progress::cancelled` answers                                     |
| `mock::calls()`, `mock::logs()` | every import called, as `interface#function`, and every log line       |
| `mock::reset()`                 | nothing granted and no history                                         |

A successful call does the least that is observable: `download::fetch` writes nothing, `programs::run` exits 0 with no
output, an `ipc` connection reads end of stream. What the mock does not model:

- State and the grant are per thread, which is per test; a plugin that runs another thread sees nothing granted.
- There is no `/data`: `std::fs` on `/data/...` touches the real filesystem.
- `app::info().online` is always true, locks are not released when a call ends (call `reset`), and notices, links and
  `open_url` have no budget, and `badge::set_badge` has no budget and checks no page.
- An `ipc` permission left out of the real grant fails the plugin's load; the mock answers `denied`.

Test the logic, not the host: the sandbox, the limits and the prompt are Hestia's own tests.

## Testing a UI module

`@hestia/ui/mock` runs a module against a scripted host, in a test, with no daemon and no frame. It enforces what the
real host enforces: the version table the module's hello names, the element allowlist and every element's property
schema, accessible names included.

```tsx
import { mockHost } from '@hestia/ui/mock';
import plugin from '../src/index';

it('lists the servers', async () => {
  const mock = mockHost(plugin, { call: (_interface, name) => (name === 'list' ? [server] : undefined) });
  const page = await mock.render('page', 'servers');
  await expect.poll(() => page.find('hestia-table')?.properties?.rows).toEqual([server]);
  page.fire('hestia-table', 'rowAction', { action: 'start', key: 'smp' });
  expect(mock.issues).toEqual([]);
  mock.end();
});
```

`script.call`, `request` and `run` answer in wire values (the shapes of
[the wire encoding](../decisions/0012-wire-json-from-the-wit-table.md)); one that is not scripted fails the module's
call. `mock.emit(interface, event)` delivers a topic event to the module's subscriptions, `mock.act(id, entry)` runs an
action and `mock.issues` lists what the host would have refused. A view is live: `text()`, `find(element)` and
`fire(element, event, detail)` read and press what the module last drew, and `changed()` resolves after its next update.
A `render` of a page or widget the module does not register, or one that answers `failed`, rejects. It runs the module
in Node or Bun with Remote DOM's polyfill; it does not draw, so layout and styling are the host's, and there is no
browser-tab form of it.

Two more hooks hold the module to the real host's rules:

- `script.navigate(path)` says whether the host would honour a `navigate`. As in the host, none is honoured unless the
  module's view was pressed (`fire`) within the last 5 seconds and a view is drawn without a failure; otherwise
  `navigate` rejects with `denied`. `mock.navigations` lists the paths honoured.
- `script.fetch(request)` answers a `fetch` with `{ status, headers, body }`, the body in padded base64 of at most
  10 MiB; an answer that is not shaped so fails the module's call. A request body over 256 KiB is refused with
  `invalid`, as the host does. The mock applies no host grant: the module's `hosts` are checked by `check` and the
  daemon, not here.

## `hestia plugin test`

```bash
hestia plugin test [dir] [-- <cargo test args>]
```

Runs the project's own `cargo test` with the project's toolchain, natively; the generated CI runs it first.

## `hestia plugin world`

```bash
hestia plugin world [dir] [--wasm <file>]
```

Builds the component (or takes `--wasm`) and the UI module, and prints the imports and exports of both (a module's
interfaces and topics are imports), the permissions the grant derives from them (required or optional, with what each
allows) and the plugins it needs. Use it to see what a dependency pulled in.

## `hestia plugin dev`

```bash
hestia config set plugins.developer true
hestia plugin dev [dir]
```

Installs the project as a dev install, rebuilds it on every change (without LTO, with the symbols a backtrace needs),
reloads it and streams the plugin's lines from the daemon's debug log. It needs the daemon and developer mode. The first
load asks for the plugin's permissions; each reload is an update of the dev install, so its settings, secrets, schedule
runs and granted optional permissions stay, and it asks again only when a rebuild widens what it asks for. A directory
created inside the project after `dev` started is not watched until it is restarted. `@unstable` imports link only here.

With a UI module (`ui-src/`), `dev` also rebuilds it with `HESTIA_DEV=1` on every change, and the new bundle digest
makes the desktop close the plugin's frame and mount the shown contributions on a fresh one. The built `ui/` (and the
file `ui_entry` names, wherever it is) and `node_modules` are not watched. Each build first removes the previous entry
and `ui/hestia.json`, so a build that fails leaves none behind.

Developer mode adds diagnostics the user never sees:

- A denial in the plugin log names the interface and function that was refused, besides the permission.
- A trap logs the guest backtrace with symbols when the component carries them.
- The console of a UI module's worker (`console.log`, `info`, `warn`, `error`, `debug`) goes to the plugin log as
  `console: "..."`, at most 20 lines a second and 2 KiB a line; what is over is dropped and counted in one line
  (`N console lines dropped`) when its second ends. Output from the module's top level, before the host starts it, is
  held and sent once it has. With developer mode off the desktop does not forward the lines and the daemon discards
  them.
- A module built by `dev` is still minified, and carries an inline source map with its sources, so the inspector shows
  them.
- The plugin manager's page shows an **Inspect plugin UI** button that opens the webview inspector, where the plugin's
  frame and worker can be debugged. A debug build of the desktop always has it; a release build needs the desktop's
  `inspector` feature, and says so when it has not.

Turning `plugins.developer` off lists every dev install as `failed` until it is turned on again.
