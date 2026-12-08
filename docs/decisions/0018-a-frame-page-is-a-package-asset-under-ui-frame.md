# A `Frame` page is a package asset shown under `ui:frame`

*Applies to: [Front-ends](../architecture/frontends.md#frame-the-visible-escape-hatch)*

**Decision.** `Frame` shows an `.html` member of the plugin's `assets/` in a visible iframe, `sandbox="allow-scripts"`
and nothing else, below a bar of host chrome that names the plugin. The `hestia-plugin` scheme serves the page and its
files at `/<plugin>/<digest>/assets/<path>`, after the daemon re-derives the approved digest (`plugin.ui.asset`), and
only for a plugin that holds `ui:frame`. Each file carries its own CSP: `default-src 'none'`, scripts, styles and
images only from `<scheme>://<host>/<plugin>/<digest>/assets/` (images also `data:`), and `connect-src`, `frame-src`,
`form-action` and `base-uri` all `'none'`. A bundle asks for `ui:frame` with `"frame": true` in `ui/hestia.json`, and
the package is refused unless that agrees with `assets/`: a page there needs `frame`, and `frame` needs a page. The page
reaches the daemon through `@hestia/ui/frame`, over the same bridge, grant and limits as the module, except that its
`navigate` is always refused.

**Why.** A page is arbitrary HTML, so the user is told the plugin draws its own content, and a `connect-src` of `'none'`
alone would leave remote scripts, styles, frames and `<base>` open. The kernel cannot see which elements a module draws,
so the page itself is what ties the permission to the package: a bundle cannot hold a page without asking for it, nor ask
for it without one. The host cannot see a press inside the page, so it cannot tell a user's `navigate` from a script's.

**Rejected.** A `ui:frame` the manifest declares: permissions are derived from what the code uses, and the table row
would have been an interface with no WIT. Detecting `Frame` in the built entry: every element is registered with the
others, so use cannot be told from import. Allowing `style-src 'unsafe-inline'` or inline scripts for convenience: a
page ships its own files. A watchdog for the page: there is no worker to stop, so a page that loops stays the user's to
close.
