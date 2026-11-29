use std::sync::atomic::{AtomicUsize, Ordering};

use tauri::http::{header, Request, Response, StatusCode};
use tauri::UriSchemeContext;

use crate::proxy::status;

pub const SCHEME: &str = "hestia-fixture";

const DOCUMENT: &str = include_str!("../isolation/frame.html");
const IPC: &str = include_str!("../isolation/ipc.js");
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
    let Some(nonce) = nonce() else {
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    };
    tracing::debug!(relaxed, "fixture frame served");
    let body = DOCUMENT
        .replace("{{nonce}}", &nonce)
        .replace("{{ipc}}", IPC)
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

fn nonce() -> Option<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).ok()?;
    Some(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[tauri::command]
pub fn canary() {
    let count = CANARY.fetch_add(1, Ordering::SeqCst) + 1;
    tracing::debug!(count, "isolation canary invoked");
}

#[tauri::command]
pub fn canary_count() -> usize {
    CANARY.load(Ordering::SeqCst)
}
