//! The isolation spike's fixture: a bare frame document under a scheme of its
//! own, and the canary command that shows whether anything the frame does ever
//! reaches a Tauri command. Compiled only with `--features isolation`, never in
//! a release build; the harness is `crates/desktop/isolation/`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::http::{header, Request, Response, StatusCode};
use tauri::UriSchemeContext;

use crate::proxy::status;

pub const SCHEME: &str = "hestia-fixture";

const DOCUMENT: &str = include_str!("../isolation/frame.html");
const BOOTSTRAP: &str = include_str!("../isolation/frame.js");
const WORKER: &str = include_str!("../isolation/worker.js");

static CANARY: AtomicUsize = AtomicUsize::new(0);

pub fn serve(_: UriSchemeContext<'_, tauri::Wry>, request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Ok(url) = reqwest::Url::parse(&request.uri().to_string()) else {
        return status(StatusCode::BAD_REQUEST);
    };
    if url.path() != "/frame.html" {
        return status(StatusCode::NOT_FOUND);
    }
    let relaxed = match url
        .query_pairs()
        .find_map(|(key, value)| (key == "csp").then(|| value.into_owned()))
        .as_deref()
    {
        None | Some("sealed") => false,
        Some("relaxed") => true,
        Some(_) => return status(StatusCode::BAD_REQUEST),
    };
    let nonce = nonce();
    tracing::debug!(relaxed, "fixture frame served");
    let body = DOCUMENT
        .replace("{{nonce}}", &nonce)
        .replace("{{bootstrap}}", BOOTSTRAP)
        .replace("{{worker}}", WORKER);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CONTENT_SECURITY_POLICY, policy(relaxed, &nonce))
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .body(body.into_bytes())
        .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR))
}

/// The design's frame CSP. `relaxed` opens `connect-src` to loopback and the
/// `ipc:` scheme so a refusal of the IPC request is the app's, not the policy's.
fn policy(relaxed: bool, nonce: &str) -> String {
    let connect = if relaxed {
        "http://127.0.0.1:* ipc: http://ipc.localhost"
    } else {
        "'none'"
    };
    format!(
        "default-src 'none'; script-src 'nonce-{nonce}'; worker-src blob:; connect-src {connect}; \
         frame-src 'none'; form-action 'none'; base-uri 'none'"
    )
}

fn nonce() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    format!("{nanos:x}")
}

/// Does nothing but count itself: a frame that runs it has escaped.
#[tauri::command]
pub fn canary() {
    let count = CANARY.fetch_add(1, Ordering::SeqCst) + 1;
    tracing::warn!(count, "isolation canary invoked");
}

#[tauri::command]
pub fn canary_count() -> usize {
    CANARY.load(Ordering::SeqCst)
}
