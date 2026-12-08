//! The `hestia-plugin` scheme: `hestia-plugin://localhost/<plugin>/<digest>/frame.html`
//! (`http://hestia-plugin.localhost/…` on WebView2) answers with the document of a plugin's
//! hidden UI frame. The daemon re-derives the digest the user approved from the stored package
//! before it hands over the module's entry script, so a package altered at rest gets no frame.
//!
//! The document carries its own CSP header rather than inheriting the app's, and the entry
//! rides in it as base64 of its UTF-8, so nothing in it can end the element or change on the
//! way: the frame's bootstrap decodes it and starts it as a blob worker, which the frame's
//! `script-src` nonce also governs. A refusal carries the same lockdown and is never cached.

use base64::Engine as _;
use client::proto::plugin::{PluginUiFrame, PluginUiFrameParams};
use tauri::http::{header, HeaderValue, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder};

use crate::bridge::{self, Bridge, CallError};
#[cfg(feature = "isolation")]
use crate::probe::variant_for;
use crate::proxy::status;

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
    let Some((plugin, digest)) = frame_of(uri) else {
        return refused(StatusCode::BAD_REQUEST);
    };
    let entry = match entry(app, &plugin, &digest).await {
        Ok(entry) => entry,
        Err(error) => {
            tracing::warn!(plugin, ?error, "plugin frame refused");
            return refused(match error.daemon_answered() {
                true => StatusCode::NOT_FOUND,
                false => StatusCode::BAD_GATEWAY,
            });
        }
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

fn frame_of(uri: &str) -> Option<(String, String)> {
    let url = reqwest::Url::parse(uri).ok()?;
    let segments: Vec<&str> = url.path_segments()?.collect();
    let &[plugin, digest, "frame.html"] = segments.as_slice() else {
        return None;
    };
    let plain = !plugin.is_empty()
        && plugin.len() <= PLUGIN_MAX
        && plugin
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let hex = digest.len() == DIGEST_LEN && digest.bytes().all(|b| b.is_ascii_hexdigit());
    (plain && hex).then(|| (plugin.to_owned(), digest.to_owned()))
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
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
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
    fn the_frame_may_load_no_image_so_it_cannot_ask_the_image_proxy_for_one() {
        let csp = policy("n0nce", NO_NETWORK);
        assert!(csp.starts_with("default-src 'none'"), "{csp}");
        for loaded in [
            "img-src",
            "style-src",
            "font-src",
            "media-src",
            "object-src",
        ] {
            assert!(!csp.contains(loaded), "{csp}");
        }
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
        ] {
            assert_eq!(frame_of(&uri).is_some(), served, "{uri}");
        }
    }
}
