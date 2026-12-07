use reqwest::header::HeaderMap;
use reqwest::{Body, Method, Response};

use super::reach::Reach;
use crate::vetting::{was_refused, Limits, Refusal};

pub(super) enum Unsent {
    Refused(Refusal),
    NonPublic,
    Timeout,
    Connect,
    Protocol,
}

/// The one way a plugin's request leaves the machine, for `wasi:http` and for a UI module's
/// `fetch` alike: only the plugin's granted hosts, over https, never to a non-public address,
/// and a redirect reaches the caller as it is.
pub(super) async fn exchange(
    plugin: &str,
    reach: &Reach,
    (method, url, headers): (Method, &str, HeaderMap),
    body: Option<Body>,
    limits: Limits,
) -> Result<Response, Unsent> {
    let builder = reach
        .policy
        .granted_request(method, url, limits)
        .map_err(|refusal| {
            tracing::warn!(plugin, %refusal, "plugin request refused");
            Unsent::Refused(refusal)
        })?;
    let mut builder = builder.headers(headers);
    if let Some(body) = body {
        builder = builder.body(body);
    }
    builder.send().await.map_err(|error| {
        if was_refused(&error) {
            tracing::warn!(plugin, "plugin request resolved to a non-public address");
            Unsent::NonPublic
        } else if error.is_timeout() {
            Unsent::Timeout
        } else if error.is_connect() {
            Unsent::Connect
        } else {
            Unsent::Protocol
        }
    })
}
