//! Test-only (`isolation` feature, refused in release): what `isolation.yml` adds to the real
//! `hestia-plugin` frame so the job can attack it. A frame document gains a probe script that runs
//! under the frame's own nonce and CSP, and `?csp=relaxed` widens `connect-src` so the job can see
//! that the IPC refusal holds without the CSP's help. The canary commands are what an escaped
//! frame would run.

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::frame::{Variant, NO_NETWORK};

const RELAXED_CONNECT: &str = "http://127.0.0.1:* ipc: http://ipc.localhost";
const SCRIPT: &str = concat!(
    "const attemptIpc = ",
    include_str!("../isolation/ipc.js"),
    ";\n",
    include_str!("../isolation/probe.js")
);

static CANARY: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn variant_for(uri: &str) -> Variant {
    let relaxed = reqwest::Url::parse(uri).is_ok_and(|url| {
        url.query_pairs()
            .any(|(key, value)| key == "csp" && value == "relaxed")
    });
    tracing::debug!(relaxed, "isolation probe attached to a frame");
    Variant {
        connect: if relaxed { RELAXED_CONNECT } else { NO_NETWORK },
        probe: Some(SCRIPT),
    }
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
