//! Remote images, fetched by the daemon so the webview never contacts a host
//! itself.

use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::contract::Contract;

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ImageFetchParams {
    pub url: String,
    /// The content source the image was listed by, such as `modrinth` or `acme.shop`. Empty for an
    /// image no content source named (a skin, an avatar, the launcher's own).
    pub source: String,
    /// A repository whose verified listing names the image; with `plugin`, and no `url` or `source`.
    pub repository: String,
    /// With `repository`, the listed plugin. Alone, the plugin whose UI draws the image: it names
    /// `url` or `asset`.
    pub plugin: String,
    /// A file under `assets/` of `plugin`'s package, with `plugin` and `digest` and no other field.
    pub asset: String,
    /// With `asset`, the digest of the bundle it is read from; a package that no longer has it
    /// answers `plugin_changed`.
    pub digest: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ImageFetchResult {
    /// Decided by sniffing the bytes, never by what the host claimed.
    pub mime: String,
    /// The image, base64-encoded; at most 10 MiB before encoding.
    pub bytes: String,
}

/// An `https` image from a public host, at most 10 MiB, served from the
/// daemon's cache when it was fetched before or the network is down. Anything
/// that is not a png, jpeg, gif, webp, avif or svg is refused.
///
/// With an empty `source` any public host will do. A non-empty `source` must name a registered
/// content source; one a plugin hosts is fetched, redirects included, only from the hosts that
/// plugin was granted. An unknown source, or a plugin that is disabled or removed, gets no image.
///
/// With `repository` and `plugin` the image is that listing's icon: the daemon takes its URL, size
/// and SHA-256 from the repository's verified index, fetches it only from the index's hosts and
/// serves a PNG or WebP that is square and within 32 to 512 pixels (no SVG). `url` and `source`
/// must then be empty.
///
/// With `plugin` alone, the image is one that plugin's UI module draws: a `url` is fetched, with
/// the same rules, only from the hosts the plugin was granted (`network:connect`, an `unhashed`
/// entry not needed; kept out of the shared image cache), and an `asset` is read from the plugin's
/// package once it matches the `digest` that was approved, and must be an image. Both queue for one of
/// the plugin's UI slots, the limits `plugin.ui.fetch` is refused by, and answer `plugin_busy` only
/// after waiting a third of this timeout. A plugin that is disabled or has no UI gets no image.
pub struct ImageFetch;
impl Contract for ImageFetch {
    const CHANNEL: &'static str = "image.fetch";
    const TIMEOUT: Duration = Duration::from_secs(30);
    type Params = ImageFetchParams;
    type Result = ImageFetchResult;
}
