//! The `hestia-plugin` scheme: `hestia-plugin://localhost/<plugin>/<digest>/frame.html`
//! (`http://hestia-plugin.localhost/…` on WebView2) answers with the document of a plugin's
//! hidden UI frame. The daemon re-derives the digest the user approved from the stored package
//! before it hands over the module's entry script, so a package altered at rest gets no frame.
//!
//! The document carries its own CSP header rather than inheriting the app's, and the entry
//! rides in it as inert text: the frame's bootstrap starts it as a blob worker, which the
//! frame's `script-src` nonce also governs.

use client::proto::plugin::{PluginUiFrame, PluginUiFrameParams};
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder};

use crate::bridge::{self, Bridge, CallError};
use crate::proxy::status;

pub const SCHEME: &str = "hestia-plugin";

const BOOTSTRAP: &str = include_str!(concat!(env!("OUT_DIR"), "/boot.js"));
const DIGEST_LEN: usize = 64;
const PLUGIN_MAX: usize = 64;
pub(crate) const NO_NETWORK: &str = "'none'";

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
        return status(StatusCode::BAD_REQUEST);
    };
    let entry = match entry(app, &plugin, &digest).await {
        Ok(entry) => entry,
        Err(error) => {
            tracing::warn!(plugin, ?error, "plugin frame refused");
            return status(StatusCode::NOT_FOUND);
        }
    };
    let Some(nonce) = nonce() else {
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    tracing::debug!(plugin, "plugin frame served");
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CONTENT_SECURITY_POLICY, policy(&nonce, NO_NETWORK))
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(document(&entry, &nonce).into_bytes())
        .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR))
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

/// The directives that hold a plugin frame; `connect` is the only one a caller may widen.
pub(crate) fn policy(nonce: &str, connect: &str) -> String {
    format!(
        "default-src 'none'; script-src 'nonce-{nonce}'; worker-src blob:; connect-src {connect}; \
         frame-src 'none'; form-action 'none'; base-uri 'none'"
    )
}

/// The entry comes first: the bootstrap reads it when it runs.
fn document(entry: &str, nonce: &str) -> String {
    format!(
        "<!doctype html><meta charset=\"utf-8\"><title>plugin</title>\
         <script id=\"hestia-entry\" type=\"text/plain\">{}</script>\
         <script nonce=\"{nonce}\">{BOOTSTRAP}</script>",
        inert(entry)
    )
}

/// A plugin's script must not end its own element or open an HTML comment; in a string or a
/// regular expression the backslash changes nothing.
fn inert(script: &str) -> String {
    let mut text = String::with_capacity(script.len());
    let mut rest = script;
    while let Some(at) = rest.find('<') {
        text.push_str(&rest[..at]);
        let tail = &rest[at..];
        let closes = tail
            .as_bytes()
            .get(..8)
            .is_some_and(|head| head.eq_ignore_ascii_case(b"</script"));
        if closes {
            text.push_str("<\\/");
            text.push_str(&tail[2..8]);
            rest = &tail[8..];
        } else if let Some(after) = tail.strip_prefix("<!--") {
            text.push_str("<\\!--");
            rest = after;
        } else {
            text.push('<');
            rest = &tail[1..];
        }
    }
    text.push_str(rest);
    text
}

pub(crate) fn nonce() -> Option<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_cannot_end_its_own_element_or_open_a_comment() {
        let page = document(
            "a = '</SCRIPT><script>x</script>'; b = '<!-- <script>';",
            "n0nce",
        );
        assert_eq!(page.matches("</script").count(), 2, "{page}");
        assert!(!page.contains("<!--"), "{page}");
        assert!(page.find("hestia-entry") < page.find("nonce=\"n0nce\""));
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
