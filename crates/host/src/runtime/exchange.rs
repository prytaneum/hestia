use reqwest::header::HeaderMap;
use reqwest::{Body, Method, Response};
use wasmtime_wasi_http::DEFAULT_FORBIDDEN_HEADERS;

use super::reach::Reach;
use crate::vetting::{was_refused, Limits};
use kernel::vetting::Refusal;

pub(super) enum Unsent {
    Refused(Refusal),
    ForbiddenHeader,
    NonPublic,
    Timeout,
    Connect,
    Protocol,
}

/// The one way a plugin's request leaves the machine, for `wasi:http` and for a UI module's
/// `fetch` alike: only the plugin's granted hosts, over https, never to a non-public address,
/// and a redirect reaches the caller as it is. A header that names the peer or frames the
/// message (`Host`, `Transfer-Encoding`, ...) is refused, or a plugin could front its request.
pub(super) async fn exchange(
    plugin: &str,
    reach: &Reach,
    method: Method,
    url: &str,
    headers: HeaderMap,
    body: Option<Body>,
    limits: Limits,
) -> Result<Response, Unsent> {
    let builder = reach
        .policy
        .granted_request(method, url, limits)
        .map_err(|refusal| {
            tracing::warn!(plugin, kind = refusal.kind(), "plugin request refused");
            Unsent::Refused(refusal)
        })?;
    if headers
        .keys()
        .any(|name| DEFAULT_FORBIDDEN_HEADERS.contains(name))
    {
        tracing::warn!(plugin, "plugin request refused for a forbidden header");
        return Err(Unsent::ForbiddenHeader);
    }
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
