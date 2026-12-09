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
//! drew. The plugin's own code cannot ask for one, by two independent walls
//! (`crates/desktop/isolation` checks both, even when handed a URL that carries the token):
//!
//! - **The token.** Every request carries `t=<token>`, a random value drawn at launch that only the
//!   trusted app page is given (`image_token`); a request without it answers 403 before the daemon
//!   is asked. A plugin's frame, `Frame` document or worker is never given it.
//! - **The CSP.** A worker's `connect-src` is `'none'`; a frame document's `img-src` falls to
//!   `default-src 'none'`; a `Frame` document's `img-src` is its own `assets/` directory plus `data:`,
//!   and its navigations are held by the main window's `frame-src`, which lists `hestia-plugin` alone,
//!   and by the shell's own navigation guard (`navigation.rs`), since on WebKitGTK the dev page's CSP
//!   alone did not refuse a page navigating itself to this scheme.
//!
//! Shell plumbing like the bridge: all policy (https only, public hosts, a
//! plugin source's granted hosts, size, sniffing, caching) is the daemon's, so
//! the webview never contacts an image host itself.

use base64::Engine as _;
use client::proto::image::{ImageFetch, ImageFetchParams};
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder};

use crate::bridge::{self, Bridge, CallError};
use crate::token::ImageToken;

pub const SCHEME: &str = "hestia-image";

pub(crate) const SVG: &str = "image/svg+xml";
/// An SVG opened directly (not through `<img>`) must not run script.
pub(crate) const SVG_CSP: &str = "script-src 'none'";
const MAX_AGE: &str = "private, max-age=86400";
/// A package's file is named by the digest of its bundle, so its URL never names other bytes.
pub(crate) const PACKAGED: &str = "private, max-age=31536000, immutable";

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
    #[cfg(feature = "isolation")]
    crate::probe::count_image_request(uri);
    let params = match admitted(uri, &app.state::<ImageToken>()) {
        Ok(params) => params,
        Err(code) => return status(code),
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

fn admitted(uri: &str, token: &ImageToken) -> Result<ImageFetchParams, StatusCode> {
    let parsed = reqwest::Url::parse(uri).map_err(|_| StatusCode::BAD_REQUEST)?;
    let pair = |name: &str| {
        parsed
            .query_pairs()
            .find_map(|(key, value)| (key == name).then(|| value.into_owned()))
            .unwrap_or_default()
    };
    if !token.admits(&pair("t")) {
        return Err(StatusCode::FORBIDDEN);
    }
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
        .ok_or(StatusCode::BAD_REQUEST)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_request_with_the_launch_token_reaches_the_daemon() {
        let token = ImageToken::generate().unwrap();
        let own = token.value();
        for (uri, expected) in [
            (
                format!("hestia-image://localhost/fetch?u=https%3A%2F%2Fx.test%2Fa.png&t={own}"),
                Ok(()),
            ),
            (
                format!("hestia-image://localhost/fetch?p=tour&a=assets%2Fa.png&d=ab&t={own}"),
                Ok(()),
            ),
            (
                "hestia-image://localhost/fetch?u=https%3A%2F%2Fx.test%2Fa.png".to_owned(),
                Err(StatusCode::FORBIDDEN),
            ),
            (
                "hestia-image://localhost/fetch?u=https%3A%2F%2Fx.test%2Fa.png&t=".to_owned(),
                Err(StatusCode::FORBIDDEN),
            ),
            (
                format!(
                    "hestia-image://localhost/fetch?u=https%3A%2F%2Fx.test%2Fa.png&t={}",
                    &own[1..]
                ),
                Err(StatusCode::FORBIDDEN),
            ),
            (
                format!("hestia-image://localhost/fetch?t={own}"),
                Err(StatusCode::BAD_REQUEST),
            ),
        ] {
            assert_eq!(admitted(&uri, &token).map(|_| ()), expected, "{uri}");
        }
    }

    #[test]
    fn the_app_may_frame_the_plugin_scheme_and_nothing_else() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let plugin = crate::frame::SCHEME;
        for key in ["csp", "devCsp"] {
            let csp = config["app"]["security"][key].as_str().unwrap();
            let sources: Vec<&str> = csp
                .split(';')
                .find_map(|directive| directive.trim().strip_prefix("frame-src "))
                .unwrap()
                .split_whitespace()
                .collect();
            assert_eq!(
                sources,
                [format!("{plugin}:"), format!("http://{plugin}.localhost")],
                "{key}"
            );
        }
    }
}
