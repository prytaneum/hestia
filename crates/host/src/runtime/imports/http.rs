use std::future::Future;
use std::sync::Arc;

use bytes::Bytes;
use http_body::Body as _;
use http_body_util::{BodyDataStream, BodyExt, LengthLimitError, Limited};
use wasmtime_wasi_http::{Error, RequestOptions, WasiBody, WasiHttpHooks};

use crate::runtime::exchange::{exchange, Unsent};
use crate::runtime::reach::Reach;
use crate::vetting::Limits;
use kernel::vetting::Refusal;

type Sent = Box<dyn Future<Output = Result<(), Error>> + Send>;

pub(in crate::runtime) struct Hooks {
    pub plugin: String,
    pub online: bool,
    pub reach: Arc<Reach>,
}

impl WasiHttpHooks for Hooks {
    fn set_host_header(&mut self) -> bool {
        false
    }

    fn send_request(
        &mut self,
        request: http::Request<WasiBody>,
        _options: Option<RequestOptions>,
        _fut: Sent,
    ) -> Box<dyn Future<Output = Result<(http::Response<WasiBody>, Sent), Error>> + Send> {
        let (plugin, reach, online) = (self.plugin.clone(), self.reach.clone(), self.online);
        Box::new(async move {
            if !online {
                tracing::info!(plugin, "plugin request refused while offline");
                return Err(Error::ConnectionRefused);
            }
            let response = send(&plugin, &reach, request).await?;
            Ok((response, Box::new(async { Ok(()) }) as Sent))
        })
    }
}

async fn send(
    plugin: &str,
    reach: &Reach,
    request: http::Request<WasiBody>,
) -> Result<http::Response<WasiBody>, Error> {
    let limits = Limits::REQUEST;
    let (parts, body) = request.into_parts();
    let url = parts.uri.to_string();
    let body =
        (!body.is_end_stream()).then(|| reqwest::Body::wrap_stream(BodyDataStream::new(body)));
    let response = exchange(
        plugin,
        reach,
        parts.method,
        &url,
        parts.headers,
        body,
        limits,
    )
    .await
    .map_err(|unsent| match unsent {
        Unsent::Refused(Refusal::BadUrl) => Error::HttpRequestUriInvalid,
        Unsent::Refused(_) | Unsent::ForbiddenHeader => Error::HttpRequestDenied,
        Unsent::NonPublic => Error::DestinationIpProhibited,
        Unsent::Timeout => Error::ConnectionTimeout,
        Unsent::Connect => Error::ConnectionRefused,
        Unsent::Protocol => Error::HttpProtocolError,
    })?;
    if let Some(length) = response.content_length().filter(|n| *n > limits.bytes) {
        return Err(Error::HttpResponseBodySize(Some(length)));
    }
    let (parts, body) = http::Response::<reqwest::Body>::from(response).into_parts();
    let body = Limited::new(body, limits.bytes as usize)
        .map_err(|error| match error.is::<LengthLimitError>() {
            true => Error::HttpResponseBodySize(None),
            false => Error::HttpProtocolError,
        })
        .map_frame(|frame| frame.map_data(Bytes::from))
        .boxed_unsync();
    Ok(http::Response::from_parts(parts, body))
}
