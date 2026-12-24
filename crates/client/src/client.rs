use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use api::protocol::{
    Download, Endpoint, Envelope, ErrorEnvelope, Method, Route, Socket, TLS_SERVER_NAME, Upload,
};
use common::error::ErrorPayload;
use futures_util::TryStreamExt;
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt, Full, StreamBody};
use hyper::body::{Body as _, Bytes, Frame, Incoming};
use hyper::header::CONTENT_TYPE;
use hyper::{Method as HttpMethod, Request, Response};
use hyper_util::client::legacy::Client as Pool;
use hyper_util::rt::{TokioExecutor, TokioTimer};
use rustls::ClientConfig;
use serde_json::Value;
use tokio::fs::File;
use tokio::io::{AsyncRead, AsyncWrite, AsyncWriteExt};
use tokio_util::io::ReaderStream;

use crate::package::Unreadable;
use crate::transport::{self, ConnectError, Connector};
use crate::{ClientError, Connection, Context};

const JSON: &str = "application/json";
const BINARY: &str = "application/octet-stream";
const UPLOAD_CHUNK: usize = 64 * 1024;

type Body = UnsyncBoxBody<Bytes, io::Error>;

pub struct Client {
    endpoint: Endpoint,
    tls: Option<Arc<ClientConfig>>,
    pool: Pool<Connector, Body>,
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
            Method::Put => HttpMethod::PUT,
            Method::Patch => HttpMethod::PATCH,
            Method::Delete => HttpMethod::DELETE,
        };
        let body = match serde_json::to_value(body)? {
            Value::Null => Bytes::new(),
            value => serde_json::to_vec(&value)?.into(),
        };
        let body = Full::new(body).map_err(|never| match never {});
        self.request::<R::Response>(method, &route.path(), JSON, body.boxed_unsync())
            .await
    }

    pub async fn upload<U: Upload>(
        &self,
        upload: &U,
        file: impl AsyncRead + Send + 'static,
        mut on_sent: impl FnMut(u64) + Send + 'static,
    ) -> Result<<U::Response as Envelope>::Payload, ClientError> {
        let mut sent = 0;
        let chunks = ReaderStream::with_capacity(file, UPLOAD_CHUNK).map_ok(move |chunk| {
            sent += chunk.len() as u64;
            on_sent(sent);
            Frame::data(chunk)
        });
        let body = StreamBody::new(chunks).boxed_unsync();
        self.request::<U::Response>(HttpMethod::POST, &upload.path(), BINARY, body)
            .await
    }

    pub async fn download<D: Download>(
        &self,
        download: &D,
        mut into: impl AsyncWrite + Unpin,
        mut on_received: impl FnMut(u64, u64),
    ) -> Result<(), ClientError> {
        let path = download.path();
        let failed = |error| ClientError::io(&path)(error);
        let empty = Full::default().map_err(|never| match never {});
        let response = self
            .respond(HttpMethod::GET, &path, BINARY, empty.boxed_unsync())
            .await?;
        if !response.status().is_success() {
            return Err(rejection(response).await?);
        }
        let mut body = response.into_body();
        let total = body.size_hint().exact().unwrap_or_default();
        let mut received = 0;
        while let Some(frame) = body.frame().await {
            let Ok(chunk) = frame?.into_data() else {
                continue;
            };
            into.write_all(&chunk).await.map_err(failed)?;
            received += chunk.len() as u64;
            on_received(received, total);
        }
        into.flush().await.map_err(failed)
    }

    pub async fn save(
        &self,
        download: &impl Download,
        target: &Path,
        on_received: impl FnMut(u64, u64),
    ) -> Result<(), ClientError> {
        let failed = |error| ClientError::io(&target.to_string_lossy())(error);
        let mut part = target.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);
        let result = async {
            let file = File::create(&part).await.map_err(failed)?;
            self.download(download, file, on_received).await?;
            let (from, to) = (part.clone(), target.to_path_buf());
            tokio::task::spawn_blocking(move || common::fs::rename(&from, &to))
                .await
                .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
                .map_err(failed)
        }
        .await;
        if result.is_err() {
            let _ = tokio::fs::remove_file(&part).await;
        }
        result
    }

    async fn request<E: Envelope>(
        &self,
        method: HttpMethod,
        path: &str,
        content_type: &'static str,
        body: Body,
    ) -> Result<E::Payload, ClientError> {
        let response = self.respond(method, path, content_type, body).await?;
        if !response.status().is_success() {
            return Err(rejection(response).await?);
        }
        let body = response.into_body().collect().await?.to_bytes();
        let response: E = if body.is_empty() {
            serde_json::from_value(Value::Null)?
        } else {
            serde_json::from_slice(&body)?
        };
        Ok(response.into_payload())
    }

    async fn respond(
        &self,
        method: HttpMethod,
        path: &str,
        content_type: &'static str,
        body: Body,
    ) -> Result<Response<Incoming>, ClientError> {
        let request = Request::builder()
            .method(method)
            .uri(format!("http://{TLS_SERVER_NAME}{path}"))
            .header(CONTENT_TYPE, content_type)
            .body(body)
            .map_err(|error| ClientError::io(path)(io::Error::other(error)))?;

        self.pool.request(request).await.map_err(|error| {
            ConnectError::find(&error)
                .or_else(|| Unreadable::find(&error))
                .unwrap_or(ClientError::Request(error))
        })
    }
}

async fn rejection(response: Response<Incoming>) -> Result<ClientError, ClientError> {
    let status = response.status();
    let body = response.into_body().collect().await?.to_bytes();
    let payload = serde_json::from_slice::<ErrorEnvelope>(&body).map_or_else(
        |_| ErrorPayload {
            code: String::new(),
            params: Default::default(),
            detail: format!("{status}: {}", String::from_utf8_lossy(&body).trim()),
        },
        |envelope| envelope.error,
    );
    Ok(ClientError::Daemon { payload })
}
