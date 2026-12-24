use std::future::Future;
use std::io;

use api::protocol::{Download, Envelope, Method, Route, Socket, Upload};
use axum::Router;
use axum::body::{Body, BodyDataStream, Bytes};
use axum::extract::rejection::RawPathParamsRejection;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::ws::rejection::WebSocketUpgradeRejection;
use axum::extract::{ConnectInfo, RawPathParams, RawQuery, State};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::{from_fn, from_fn_with_state};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, MethodRouter, get, on, post};
use futures_util::TryStreamExt;
use futures_util::stream::MapErr;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::fs::File;
use tokio::io::AsyncReadExt;
use tokio_util::io::{ReaderStream, StreamReader};

use crate::DaemonError;
use crate::error::{ApiError, RequestError};
use crate::listener::Peer;
use crate::middleware::{Access, local, paired};
use crate::routes::{catalog, clients, events, pairing, servers, stats, system};
use crate::state::AppState;

const JSON: &str = "application/json";
const BINARY: &str = "application/octet-stream";
const DOWNLOAD_CHUNK: usize = 64 * 1024;

pub type UploadBody = StreamReader<MapErr<BodyDataStream, fn(axum::Error) -> io::Error>, Bytes>;
pub type DownloadBody = (File, u64);

pub fn router(state: AppState) -> Router {
    let mut routes = Routes::default();
    system::register(&mut routes);
    pairing::register(&mut routes);
    clients::register(&mut routes);
    servers::server::register(&mut routes);
    servers::properties::register(&mut routes);
    servers::lifecycle::register(&mut routes);
    servers::console::register(&mut routes);
    servers::logs::register(&mut routes);
    servers::content::register(&mut routes);
    servers::pack::register(&mut routes);
    servers::worlds::register(&mut routes);
    servers::players::register(&mut routes);
    servers::files::register(&mut routes);
    servers::backups::register(&mut routes);
    servers::tasks::register(&mut routes);
    catalog::register(&mut routes);
    events::register(&mut routes);
    stats::register(&mut routes);
    routes.into_router(state)
}

#[derive(Clone)]
pub struct Ctx {
    pub state: AppState,
    pub peer: Peer,
}

#[derive(Default)]
pub struct Routes {
    public: Router<AppState>,
    paired: Router<AppState>,
    local: Router<AppState>,
}

impl Routes {
    pub fn add<R, F, Fut>(&mut self, access: Access, handler: F) -> &mut Self
    where
        R: Route + DeserializeOwned + Send + 'static,
        R::Body: Send,
        F: Fn(Ctx, R, R::Body) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Result<<R::Response as Envelope>::Payload, ApiError>> + Send + 'static,
    {
        self.mount(access, R::PATH, method_router::<R, F, Fut>(handler))
    }

    pub fn socket<S, F, Fut>(&mut self, access: Access, handler: F) -> &mut Self
    where
        S: Socket + DeserializeOwned + Send + 'static,
        F: Fn(Ctx, S, WebSocketUpgrade) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Result<Response, ApiError>> + Send + 'static,
    {
        self.mount(access, S::PATH, socket_router::<S, F, Fut>(handler))
    }

    pub fn upload<U, F, Fut>(&mut self, access: Access, handler: F) -> &mut Self
    where
        U: Upload + DeserializeOwned + Send + 'static,
        F: Fn(Ctx, U, UploadBody) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Result<<U::Response as Envelope>::Payload, ApiError>> + Send + 'static,
    {
        self.mount(access, U::PATH, upload_router::<U, F, Fut>(handler))
    }

    pub fn download<D, F, Fut>(&mut self, access: Access, handler: F) -> &mut Self
    where
        D: Download + DeserializeOwned + Send + 'static,
        F: Fn(Ctx, D) -> Fut + Clone + Send + Sync + 'static,
        Fut: Future<Output = Result<DownloadBody, ApiError>> + Send + 'static,
    {
        self.mount(access, D::PATH, download_router::<D, F, Fut>(handler))
    }

    fn mount(&mut self, access: Access, path: &str, route: MethodRouter<AppState>) -> &mut Self {
        let router = match access {
            Access::Public => &mut self.public,
            Access::Paired => &mut self.paired,
            Access::Local => &mut self.local,
        };
        *router = std::mem::take(router).route(path, route);
        self
    }

    pub fn into_router(self, state: AppState) -> Router {
        let paired = self
            .paired
            .route_layer(from_fn_with_state(state.clone(), paired));
        let local = self.local.route_layer(from_fn(local));
        self.public
            .merge(paired)
            .merge(local)
            .fallback(|| async { ApiError::from(RequestError::UnknownRoute) })
            .method_not_allowed_fallback(|| async { ApiError::method_not_allowed() })
            .with_state(state)
    }
}

fn method_router<R, F, Fut>(handler: F) -> MethodRouter<AppState>
where
    R: Route + DeserializeOwned + Send + 'static,
    R::Body: Send,
    F: Fn(Ctx, R, R::Body) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<<R::Response as Envelope>::Payload, ApiError>> + Send + 'static,
{
    let filter = match R::METHOD {
        Method::Get => MethodFilter::GET,
        Method::Post => MethodFilter::POST,
        Method::Put => MethodFilter::PUT,
        Method::Patch => MethodFilter::PATCH,
        Method::Delete => MethodFilter::DELETE,
    };
    on(
        filter,
        move |State(state): State<AppState>,
              ConnectInfo(peer): ConnectInfo<Peer>,
              params: Result<RawPathParams, RawPathParamsRejection>,
              RawQuery(query): RawQuery,
              body: Bytes| {
            let handler = handler.clone();
            async move {
                let route = route::<R>(params, query.as_deref())?;
                let body = body_value::<R::Body>(&body)?;
                let payload = handler(Ctx { state, peer }, route, body).await?;
                encode(&R::Response::from_payload(payload))
            }
        },
    )
}

fn socket_router<S, F, Fut>(handler: F) -> MethodRouter<AppState>
where
    S: Socket + DeserializeOwned + Send + 'static,
    F: Fn(Ctx, S, WebSocketUpgrade) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<Response, ApiError>> + Send + 'static,
{
    get(
        move |State(state): State<AppState>,
              ConnectInfo(peer): ConnectInfo<Peer>,
              params: Result<RawPathParams, RawPathParamsRejection>,
              RawQuery(query): RawQuery,
              upgrade: Result<WebSocketUpgrade, WebSocketUpgradeRejection>| {
            let handler = handler.clone();
            async move {
                let socket = route::<S>(params, query.as_deref())?;
                let upgrade = upgrade.map_err(|error| invalid(error.body_text()))?;
                handler(Ctx { state, peer }, socket, upgrade).await
            }
        },
    )
}

fn upload_router<U, F, Fut>(handler: F) -> MethodRouter<AppState>
where
    U: Upload + DeserializeOwned + Send + 'static,
    F: Fn(Ctx, U, UploadBody) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<<U::Response as Envelope>::Payload, ApiError>> + Send + 'static,
{
    post(
        move |State(state): State<AppState>,
              ConnectInfo(peer): ConnectInfo<Peer>,
              params: Result<RawPathParams, RawPathParamsRejection>,
              RawQuery(query): RawQuery,
              body: Body| {
            let handler = handler.clone();
            async move {
                let upload = route::<U>(params, query.as_deref())?;
                let body = body
                    .into_data_stream()
                    .map_err(io::Error::other as fn(_) -> _);
                let payload = handler(Ctx { state, peer }, upload, StreamReader::new(body)).await?;
                encode(&U::Response::from_payload(payload))
            }
        },
    )
}

fn download_router<D, F, Fut>(handler: F) -> MethodRouter<AppState>
where
    D: Download + DeserializeOwned + Send + 'static,
    F: Fn(Ctx, D) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<DownloadBody, ApiError>> + Send + 'static,
{
    get(
        move |State(state): State<AppState>,
              ConnectInfo(peer): ConnectInfo<Peer>,
              params: Result<RawPathParams, RawPathParamsRejection>,
              RawQuery(query): RawQuery| {
            let handler = handler.clone();
            async move {
                let download = route::<D>(params, query.as_deref())?;
                let (file, size) = handler(Ctx { state, peer }, download).await?;
                let chunks = ReaderStream::with_capacity(file.take(size), DOWNLOAD_CHUNK);
                let headers = [
                    (CONTENT_TYPE, HeaderValue::from_static(BINARY)),
                    (CONTENT_LENGTH, HeaderValue::from(size)),
                ];
                Ok::<_, ApiError>((headers, Body::from_stream(chunks)))
            }
        },
    )
}

fn route<R: DeserializeOwned>(
    params: Result<RawPathParams, RawPathParamsRejection>,
    query: Option<&str>,
) -> Result<R, ApiError> {
    let params = match params {
        Ok(params) => params
            .iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
        Err(RawPathParamsRejection::MissingPathParams(_)) => Vec::new(),
        Err(rejection) => return Err(RequestError::InvalidRequest(rejection.body_text()).into()),
    };
    let mut encoded = serde_urlencoded::to_string(params).map_err(invalid)?;
    if let Some(query) = query.filter(|query| !query.is_empty()) {
        if !encoded.is_empty() {
            encoded.push('&');
        }
        encoded.push_str(query);
    }
    serde_urlencoded::from_str(&encoded).map_err(invalid)
}

fn body_value<T: DeserializeOwned>(body: &Bytes) -> Result<T, ApiError> {
    let value = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(body).map_err(invalid)?
    };
    serde_json::from_value(value).map_err(invalid)
}

fn encode(response: &impl Serialize) -> Result<Response, ApiError> {
    let value = serde_json::to_value(response).map_err(DaemonError::from)?;
    if value.is_null() {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let bytes = serde_json::to_vec(&value).map_err(DaemonError::from)?;
    Ok(([(CONTENT_TYPE, JSON)], bytes).into_response())
}

fn invalid(error: impl std::fmt::Display) -> ApiError {
    RequestError::InvalidRequest(error.to_string()).into()
}
