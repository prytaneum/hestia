# A plugin's icon is signed with its package and its listing is signed in the index

*Applies to: [The plugin kernel](../architecture/plugins.md#the-catalogue-and-what-a-front-end-reads)*

**Decision.** The author signs the plugin's icon inside its package, and the repository signs each listing's `name`,
`summary` and icon in its index. Every icon is checked by its header alone, and a listing icon is fetched through
`image.fetch`, which takes its URL and digest from the verified index, kept on disk for display.

**Why.** An installed list needs icons with no network, and a catalogue needs name, summary and icon without
downloading a package per listing. A small file can declare huge dimensions that the webview then decodes, so a
signature alone is not enough. One image pipeline keeps its cache, offline answer and vetting.

**Rejected.** A bespoke `plugin.repo.icon` channel: a second cache and a base64 transport beside `image.fetch`. An
unsigned bundled icon: a tampered file would pass for the author's. A fixed `icon.png` beside the manifest with no
`icon` key: the author could not say what they meant or keep the file elsewhere in the project. Reading listing
metadata from each release's package: a download per listing. Decoding with the `image` crate: `kernel` cannot depend
on it. Keeping listings in memory only: a restart offline would lose every listing icon.
