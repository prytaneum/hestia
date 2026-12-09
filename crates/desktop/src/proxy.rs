//! The `hestia-image` scheme: `hestia-image://localhost/fetch?u=<encoded url>[&s=<source>]`
//! (`http://hestia-image.localhost/…` on WebView2) answers with a remote image
//! the daemon fetched through `image.fetch`. `s` names the content source that
//! listed the image and is passed on as is; without it the image is no source's.
//! `r=<repository>&p=<plugin>` replace `u`: the daemon looks that listing's icon up itself,
//! so the webview never names its URL.
//!
//! `p=<plugin>` with `u` or `a=<assets/ path>&d=<bundle digest>` (and no `r` or `s`) is an image a
//! plugin's UI draws: the daemon holds a `u` to that plugin's granted hosts and reads an `a` from
//! its package at that digest. Only the receiver builds such a URL, from the plugin of the frame it
//! drew. The plugin's own code cannot ask for one: its worker's `connect-src` is `'none'` and the
//! frame document's `img-src` falls to `default-src 'none'` (`crates/desktop/isolation` checks both).
//!
//! Shell plumbing like the bridge: all policy (https only, public hosts, a
//! plugin source's granted hosts, size, sniffing, caching) is the daemon's, so
//! the webview never contacts an image host itself.

use base64::Engine as _;
use client::proto::image::{ImageFetch, ImageFetchParams};
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder};

use crate::bridge::{self, Bridge, CallError};

pub const SCHEME: &str = "hestia-image";

pub(crate) const SVG: &str = "image/svg+xml";
/// An SVG opened directly (not through `<img>`) must not run script.
pub(crate) const SVG_CSP: &str = "script-src 'none'";
const MAX_AGE: &str = "private, max-age=86400";
/// A package's file is named by the digest of its bundle, so its URL never names other bytes.
const PACKAGED: &str = "private, max-age=31536000, immutable";

pub fn serve(
    ctx: UriSchemeContext<'_, tauri::Wry>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = ctx.app_handle().clone();
    let uri = request.uri().to_string();
    tauri::async_runtime::spawn(async move {
        responder.respond(respond(&app, &uri).await);
    });
}

async fn respond(app: &AppHandle, uri: &str) -> Response<Vec<u8>> {
    let Some(params) = remote_image(uri) else {
        return status(StatusCode::BAD_REQUEST);
    };
    let cache = if params.asset.is_empty() {
        MAX_AGE
    } else {
        PACKAGED
    };
    match fetch(app, params).await {
        Ok((mime, bytes)) => image(&mime, bytes, cache),
        Err(error) => {
            tracing::debug!(?error, "remote image not served");
            status(StatusCode::BAD_GATEWAY)
        }
    }
}

fn remote_image(uri: &str) -> Option<ImageFetchParams> {
    let parsed = reqwest::Url::parse(uri).ok()?;
    let pair = |name: &str| {
        parsed
            .query_pairs()
            .find_map(|(key, value)| (key == name).then(|| value.into_owned()))
            .unwrap_or_default()
    };
    let params = ImageFetchParams {
        url: pair("u"),
        source: pair("s"),
        repository: pair("r"),
        plugin: pair("p"),
        asset: pair("a"),
        digest: pair("d"),
    };
    (!params.url.is_empty() || !params.repository.is_empty() || !params.asset.is_empty())
        .then_some(params)
}

async fn fetch(app: &AppHandle, params: ImageFetchParams) -> Result<(String, Vec<u8>), CallError> {
    let bridge = app.state::<Bridge>();
    let client = bridge::acquire(app, &bridge).await?;
    let fetched = client.session().call::<ImageFetch>(&params).await?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(fetched.bytes)
        .map_err(|error| CallError::other(error.to_string()))?;
    Ok((fetched.mime, bytes))
}

fn image(mime: &str, bytes: Vec<u8>, cache: &str) -> Response<Vec<u8>> {
    let mut response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, cache)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        // WebGL refuses a cross-origin texture without it (the 3D skin preview).
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*");
    if mime == SVG {
        response = response.header(header::CONTENT_SECURITY_POLICY, SVG_CSP);
    }
    response
        .body(bytes)
        .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR))
}

pub(crate) fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = code;
    response
}
