use std::sync::Arc;

use api::protocol::{Endpoint, Envelope, ErrorEnvelope, Method, Route, Socket, TLS_SERVER_NAME};
use common::error::ErrorPayload;
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::header::CONTENT_TYPE;
use hyper::{Method as HttpMethod, Request};
use hyper_util::client::legacy::Client as Pool;
use hyper_util::rt::{TokioExecutor, TokioTimer};
use rustls::ClientConfig;
use serde_json::Value;

use crate::transport::{self, ConnectError, Connector};
use crate::{ClientError, Connection, Context};

const JSON: &str = "application/json";

pub struct Client {
    endpoint: Endpoint,
    tls: Option<Arc<ClientConfig>>,
    pool: Pool<Connector, Full<Bytes>>,
}

impl Client {
    pub fn new(context: &Context) -> Result<Self, ClientError> {
        let tls = context
            .credentials
            .as_ref()
            .map(|credentials| transport::client_config(credentials.ca, Some(credentials)))
            .transpose()?;
        Ok(Self::with_tls(context.endpoint.clone(), tls))
    }

    pub(crate) fn with_tls(endpoint: Endpoint, tls: Option<Arc<ClientConfig>>) -> Self {
        let pool = Pool::builder(TokioExecutor::new())
            .pool_timer(TokioTimer::new())
            .build(Connector::new(endpoint.clone(), tls.clone()));
        Self {
            endpoint,
            tls,
            pool,
        }
    }

    pub fn endpoint(&self) -> &Endpoint {
        &self.endpoint
    }

    pub async fn open<S: Socket>(&self, socket: &S) -> Result<Connection<S>, ClientError> {
        let io = transport::connect(&self.endpoint, self.tls.as_ref()).await?;
        Connection::open(io, format!("ws://{TLS_SERVER_NAME}{}", socket.path())).await
    }

    pub async fn send<R: Route>(
        &self,
        route: &R,
        body: &R::Body,
    ) -> Result<<R::Response as Envelope>::Payload, ClientError> {
        let method = match R::METHOD {
            Method::Get => HttpMethod::GET,
            Method::Post => HttpMethod::POST,
            Method::Patch => HttpMethod::PATCH,
            Method::Delete => HttpMethod::DELETE,
        };
        let body = match serde_json::to_value(body)? {
            Value::Null => Bytes::new(),
            value => serde_json::to_vec(&value)?.into(),
        };
        let path = route.path();
        let request = Request::builder()
            .method(method)
            .uri(format!("http://{TLS_SERVER_NAME}{path}"))
            .header(CONTENT_TYPE, JSON)
            .body(Full::new(body))
            .map_err(|error| ClientError::io(&path)(std::io::Error::other(error)))?;

        let response =
            self.pool.request(request).await.map_err(|error| {
                ConnectError::find(&error).unwrap_or(ClientError::Request(error))
            })?;
        let status = response.status();
        let body = response.into_body().collect().await?.to_bytes();
        if status.is_success() {
            let response: R::Response = if body.is_empty() {
                serde_json::from_value(Value::Null)?
            } else {
                serde_json::from_slice(&body)?
            };
            return Ok(response.into_payload());
        }
        let payload = serde_json::from_slice::<ErrorEnvelope>(&body).map_or_else(
            |_| ErrorPayload {
                code: String::new(),
                params: Default::default(),
                detail: format!("{status}: {}", String::from_utf8_lossy(&body).trim()),
            },
            |envelope| envelope.error,
        );
        Err(ClientError::Daemon { payload })
    }
}
