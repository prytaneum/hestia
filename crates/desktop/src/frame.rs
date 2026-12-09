//! The `hestia-plugin` scheme: `hestia-plugin://localhost/<plugin>/<digest>/frame.html`
//! (`http://hestia-plugin.localhost/…` on WebView2) answers with the document of a plugin's
//! hidden UI frame. The daemon re-derives the digest the user approved from the stored package
//! before it hands over the module's entry script, so a package altered at rest gets no frame.
//!
//! The document carries its own CSP header rather than inheriting the app's, and the entry
//! rides in it as base64 of its UTF-8, so nothing in it can end the element or change on the
//! way: the frame's bootstrap decodes it and starts it as a blob worker, which the frame's
//! `script-src` nonce also governs. A refusal carries the same lockdown and is never cached.
//!
//! `/<plugin>/<digest>/assets/<path>` serves a file of the plugin's `assets/` to a visible
//! `Frame`, from the same verified package and only to a plugin holding `ui:frame`. Each file
//! carries a CSP that lets it load scripts, styles and images from that one directory and
//! nothing else (an SVG, which is only ever an image, gets `script-src 'none'`). The digest in the
//! URL names the bytes, so a file is cached for a year; the daemon holds each read to one of the
//! plugin's UI slots and answers `plugin_busy` when none frees up, which is a 503 here.

use base64::Engine as _;
use client::proto::plugin::{
    PluginUiAsset, PluginUiAssetParams, PluginUiFrame, PluginUiFrameParams,
};
use tauri::http::{header, HeaderValue, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder};

use crate::bridge::{self, Bridge, CallError};
#[cfg(feature = "isolation")]
use crate::probe::variant_for;
use crate::proxy::{self, status};
use crate::token::random_hex;

pub const SCHEME: &str = "hestia-plugin";

const BOOTSTRAP: &str = include_str!(concat!(env!("OUT_DIR"), "/boot.js"));
const DIGEST_LEN: usize = 64;
const PLUGIN_MAX: usize = 64;
pub(crate) const NO_NETWORK: &str = "'none'";

pub(crate) struct Variant {
    pub connect: &'static str,
    pub probe: Option<&'static str>,
}

#[cfg(not(feature = "isolation"))]
fn variant_for(_: &str) -> Variant {
    Variant {
        connect: NO_NETWORK,
        probe: None,
    }
}

pub(crate) fn plain_plugin(plugin: &str) -> bool {
    !plugin.is_empty()
        && plugin.len() <= PLUGIN_MAX
        && plugin
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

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
    let Some(asked) = Asked::of(uri) else {
        return refused(StatusCode::BAD_REQUEST);
    };
    match &asked.target {
        Target::Frame => frame(app, uri, &asked.plugin, &asked.digest).await,
        Target::Asset(path) => asset(app, &asked, path).await,
    }
}

fn denied(plugin: &str, error: &CallError, what: &str) -> Response<Vec<u8>> {
    tracing::debug!(plugin, ?error, "plugin {what} refused");
    refused(match (error.busy(), error.daemon_answered()) {
        (true, _) => StatusCode::SERVICE_UNAVAILABLE,
        (false, true) => StatusCode::NOT_FOUND,
        (false, false) => StatusCode::BAD_GATEWAY,
    })
}

async fn frame(app: &AppHandle, uri: &str, plugin: &str, digest: &str) -> Response<Vec<u8>> {
    let entry = match entry(app, plugin, digest).await {
        Ok(entry) => entry,
        Err(error) => return denied(plugin, &error, "frame"),
    };
    let Some(nonce) = nonce() else {
        return refused(StatusCode::INTERNAL_SERVER_ERROR);
    };
    tracing::debug!(plugin, "plugin frame served");
    let variant = variant_for(uri);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(
            header::CONTENT_SECURITY_POLICY,
            policy(&nonce, variant.connect),
        )
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(document(&entry, &nonce, variant.probe).into_bytes())
        .unwrap_or_else(|_| refused(StatusCode::INTERNAL_SERVER_ERROR))
}

fn refused(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = status(code);
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

enum Target {
    Frame,
    Asset(String),
}

struct Asked {
    plugin: String,
    digest: String,
    target: Target,
    /// `scheme://host` as the webview addressed the scheme, which a CSP source must repeat.
    origin: String,
}

impl Asked {
    fn of(uri: &str) -> Option<Self> {
        let url = reqwest::Url::parse(uri).ok()?;
        let segments: Vec<&str> = url.path_segments()?.collect();
        let [plugin, digest, rest @ ..] = segments.as_slice() else {
            return None;
        };
        let plain = plain_plugin(plugin);
        let hex = digest.len() == DIGEST_LEN && digest.bytes().all(|b| b.is_ascii_hexdigit());
        let target = match rest {
            ["frame.html"] => Target::Frame,
            ["assets", names @ ..] if !names.is_empty() && names.iter().all(|n| !n.is_empty()) => {
                Target::Asset(format!("assets/{}", names.join("/")))
            }
            _ => return None,
        };
        let origin = format!("{}://{}", url.scheme(), url.host_str()?);
        (plain && hex).then(|| Asked {
            plugin: (*plugin).to_owned(),
            digest: (*digest).to_owned(),
            target,
            origin,
        })
    }
}

async fn asset(app: &AppHandle, asked: &Asked, path: &str) -> Response<Vec<u8>> {
    let Some(kind) = content_type(path) else {
        return refused(StatusCode::NOT_FOUND);
    };
    let plugin = asked.plugin.as_str();
    let body = match asset_body(app, plugin, &asked.digest, path).await {
        Ok(body) => body,
        Err(error) => return denied(plugin, &error, "asset"),
    };
    tracing::debug!(plugin, size = body.len(), "plugin asset served");
    file(kind, body, asked)
}

fn file(kind: &str, body: Vec<u8>, asked: &Asked) -> Response<Vec<u8>> {
    let policy = match kind {
        proxy::SVG => proxy::SVG_CSP.to_owned(),
        _ => document_policy(asked),
    };
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, kind)
        .header(header::CONTENT_SECURITY_POLICY, policy)
        .header(header::CACHE_CONTROL, proxy::PACKAGED)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(body)
        .unwrap_or_else(|_| refused(StatusCode::INTERNAL_SERVER_ERROR))
}

async fn asset_body(
    app: &AppHandle,
    plugin: &str,
    digest: &str,
    path: &str,
) -> Result<Vec<u8>, CallError> {
    let bridge = app.state::<Bridge>();
    let client = bridge::acquire(app, &bridge).await?;
    let params = PluginUiAssetParams {
        plugin: plugin.to_owned(),
        digest: digest.to_owned(),
        path: path.to_owned(),
    };
    let body = client.session().call::<PluginUiAsset>(&params).await?.body;
    base64::engine::general_purpose::STANDARD
        .decode(body)
        .map_err(|error| CallError::other(error.to_string()))
}

/// What a page may load besides itself: scripts, styles and images from the plugin's own
/// `assets/` directory at this digest, never inline and never from another path or plugin.
fn document_policy(asked: &Asked) -> String {
    let own = format!("{}/{}/{}/assets/", asked.origin, asked.plugin, asked.digest);
    format!(
        "default-src 'none'; script-src {own}; style-src {own}; img-src {own} data:; \
         connect-src {NO_NETWORK}; frame-src 'none'; form-action 'none'; base-uri 'none'"
    )
}

fn content_type(path: &str) -> Option<&'static str> {
    let (_, extension) = path.rsplit_once('.')?;
    Some(match extension.to_ascii_lowercase().as_str() {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => return None,
    })
}

async fn entry(app: &AppHandle, plugin: &str, digest: &str) -> Result<String, CallError> {
    let bridge = app.state::<Bridge>();
    let client = bridge::acquire(app, &bridge).await?;
    let params = PluginUiFrameParams {
        plugin: plugin.to_owned(),
        digest: digest.to_owned(),
    };
    Ok(client.session().call::<PluginUiFrame>(&params).await?.entry)
}

fn policy(nonce: &str, connect: &str) -> String {
    format!(
        "default-src 'none'; script-src 'nonce-{nonce}'; worker-src blob:; connect-src {connect}; \
         frame-src 'none'; form-action 'none'; base-uri 'none'"
    )
}

fn document(entry: &str, nonce: &str, probe: Option<&str>) -> String {
    let probe = probe.map_or_else(String::new, |script| {
        format!("<script nonce=\"{nonce}\">{script}</script>")
    });
    format!(
        "<!doctype html><meta charset=\"utf-8\"><title>plugin</title>\
         <script id=\"hestia-entry\" type=\"text/plain\">{}</script>\
         <script nonce=\"{nonce}\">{BOOTSTRAP}</script>{probe}",
        base64::engine::general_purpose::STANDARD.encode(entry)
    )
}

fn nonce() -> Option<String> {
    random_hex(16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_cannot_end_its_own_element_or_open_a_comment() {
        let entry = "a = '</SCRIPT><script>x</script>'; b = '<!-- <script>'; c = /<!--/u; \0";
        let page = document(entry, "n0nce", None);
        assert_eq!(page.matches("</script").count(), 2, "{page}");
        assert!(!page.contains("<!--"), "{page}");
        let encoded = base64::engine::general_purpose::STANDARD.encode(entry);
        assert!(page.contains(&format!(">{encoded}</script>")), "{page}");
        assert!(page.find("hestia-entry") < page.find("nonce=\"n0nce\""));
    }

    #[test]
    fn a_refusal_holds_no_script_and_is_never_cached() {
        let response = refused(StatusCode::BAD_GATEWAY);
        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);
        assert_eq!(
            response.headers()[header::CONTENT_SECURITY_POLICY],
            "default-src 'none'"
        );
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    }

    #[test]
    fn only_a_plugin_digest_path_is_a_frame() {
        let digest = "ab".repeat(32);
        for (uri, served) in [
            (
                format!("hestia-plugin://localhost/tour/{digest}/frame.html"),
                true,
            ),
            (
                format!("http://hestia-plugin.localhost/tour/{digest}/frame.html"),
                true,
            ),
            (
                format!("hestia-plugin://localhost/Tour/{digest}/frame.html"),
                false,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}/other.html"),
                false,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}%2Fframe.html"),
                false,
            ),
            (
                "hestia-plugin://localhost/tour/abc/frame.html".to_owned(),
                false,
            ),
            (
                format!("hestia-plugin://localhost/../{digest}/frame.html"),
                false,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}/assets/page.html"),
                true,
            ),
            (
                format!("http://hestia-plugin.localhost/tour/{digest}/assets/a/b.js?x=1"),
                true,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}/assets"),
                false,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}/assets//page.html"),
                false,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}/ui/main.js"),
                false,
            ),
            (
                format!("hestia-plugin://localhost/tour/{digest}/assets/../ui/main.js"),
                false,
            ),
        ] {
            assert_eq!(Asked::of(&uri).is_some(), served, "{uri}");
        }
    }

    #[test]
    fn a_file_is_cached_by_its_digest_and_an_svg_runs_no_script() {
        let digest = "ab".repeat(32);
        let asked = Asked::of(&format!(
            "hestia-plugin://localhost/tour/{digest}/assets/a.svg"
        ))
        .unwrap();
        for (path, policy) in [
            ("assets/a.svg", proxy::SVG_CSP.to_owned()),
            ("assets/a.html", document_policy(&asked)),
        ] {
            let response = file(content_type(path).unwrap(), Vec::new(), &asked);
            assert_eq!(
                response.headers()[header::CONTENT_SECURITY_POLICY],
                policy.as_str()
            );
            assert_eq!(response.headers()[header::CACHE_CONTROL], proxy::PACKAGED);
        }
    }

    #[test]
    fn a_page_may_load_only_from_its_own_digest_directory() {
        let digest = "ab".repeat(32);
        for origin in [
            "hestia-plugin://localhost",
            "http://hestia-plugin.localhost",
        ] {
            let asked = Asked::of(&format!("{origin}/tour/{digest}/assets/page.html")).unwrap();
            let own = format!("{origin}/tour/{digest}/assets/");
            assert_eq!(
                document_policy(&asked),
                format!(
                    "default-src 'none'; script-src {own}; style-src {own}; img-src {own} data:; \
                     connect-src 'none'; frame-src 'none'; form-action 'none'; base-uri 'none'"
                )
            );
        }
    }
}
