use std::future::Future;

use api::protocol::{Method, Route};
use axum::Router;
use axum::body::Bytes;
use axum::extract::rejection::RawPathParamsRejection;
use axum::extract::{ConnectInfo, RawPathParams, State};
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, MethodRouter, on};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::Access;
use super::guard;
use crate::listener::Peer;
use crate::state::AppState;
use crate::{ApiError, DaemonError};

const JSON: &str = "application/json";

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
        Fut: Future<Output = Result<R::Response, ApiError>> + Send + 'static,
    {
        let router = match access {
            Access::Public => &mut self.public,
            Access::Paired => &mut self.paired,
            Access::Local => &mut self.local,
        };
        *router = std::mem::take(router).route(R::PATH, method_router::<R, F, Fut>(handler));
        self
    }

    pub fn into_router(self, state: AppState) -> Router {
        let paired = self
            .paired
            .route_layer(middleware::from_fn_with_state(state.clone(), guard::paired));
        let local = self.local.route_layer(middleware::from_fn(guard::local));
        self.public.merge(paired).merge(local).with_state(state)
    }
}

fn method_router<R, F, Fut>(handler: F) -> MethodRouter<AppState>
where
    R: Route + DeserializeOwned + Send + 'static,
    R::Body: Send,
    F: Fn(Ctx, R, R::Body) -> Fut + Clone + Send + Sync + 'static,
    Fut: Future<Output = Result<R::Response, ApiError>> + Send + 'static,
{
    let filter = match R::METHOD {
        Method::Get => MethodFilter::GET,
        Method::Post => MethodFilter::POST,
        Method::Delete => MethodFilter::DELETE,
    };
    on(
        filter,
        move |State(state): State<AppState>,
              ConnectInfo(peer): ConnectInfo<Peer>,
              params: Result<RawPathParams, RawPathParamsRejection>,
              body: Bytes| {
            let handler = handler.clone();
            async move {
                let route = decode::<R>(path_value(params)?)?;
                let body = decode::<R::Body>(body_value(&body)?)?;
                encode(&handler(Ctx { state, peer }, route, body).await?)
            }
        },
    )
}

fn path_value(params: Result<RawPathParams, RawPathParamsRejection>) -> Result<Value, ApiError> {
    match params {
        Ok(params) if params.iter().next().is_some() => Ok(Value::Object(
            params
                .iter()
                .map(|(key, value)| (key.to_owned(), Value::String(value.to_owned())))
                .collect::<Map<_, _>>(),
        )),
        Ok(_) | Err(RawPathParamsRejection::MissingPathParams(_)) => Ok(Value::Null),
        Err(rejection) => Err(ApiError::InvalidRequest(rejection.body_text())),
    }
}

fn body_value(body: &Bytes) -> Result<Value, ApiError> {
    if body.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(body).map_err(|error| ApiError::InvalidRequest(error.to_string()))
}

fn decode<T: DeserializeOwned>(value: Value) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|error| ApiError::InvalidRequest(error.to_string()))
}

fn encode(response: &impl Serialize) -> Result<Response, ApiError> {
    let value = serde_json::to_value(response).map_err(DaemonError::from)?;
    if value.is_null() {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let bytes = serde_json::to_vec(&value).map_err(DaemonError::from)?;
    Ok(([(CONTENT_TYPE, JSON)], bytes).into_response())
}
