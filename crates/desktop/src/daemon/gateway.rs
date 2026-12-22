use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use api::frontend::{RouteVisitor, routes};
use api::protocol::{Envelope, Route};
use client::Client;
use common::error::ErrorPayload;
use serde::Serialize;
use serde_json::Value;
use ts_rs::TS;

type Reply = Pin<Box<dyn Future<Output = Result<Value, ErrorPayload>> + Send>>;
type Handler = fn(Arc<Client>, Value, Value) -> Reply;

pub struct Gateway {
    handlers: BTreeMap<String, Handler>,
}

impl Gateway {
    pub fn new() -> Self {
        let mut gateway = Self {
            handlers: BTreeMap::new(),
        };
        routes(&mut gateway);
        gateway
    }

    pub async fn send(
        &self,
        client: Arc<Client>,
        route: &str,
        params: Value,
        body: Value,
    ) -> Result<Value, ErrorPayload> {
        let handler = self.handlers.get(route).ok_or_else(|| {
            ErrorPayload::internal(format_args!("route {route:?} is not available to the UI"))
        })?;
        handler(client, params, body).await
    }
}

impl RouteVisitor for Gateway {
    fn visit<R>(&mut self)
    where
        R: Route + TS + Send + Sync + 'static,
        R::Body: TS + Send + Sync + 'static,
        <R::Response as Envelope>::Payload: Serialize + TS + 'static,
    {
        self.handlers.insert(
            format!("{} {}", R::METHOD, R::PATH),
            |client, params, body| Box::pin(forward::<R>(client, params, body)),
        );
    }
}

async fn forward<R>(client: Arc<Client>, params: Value, body: Value) -> Result<Value, ErrorPayload>
where
    R: Route + Send + Sync,
    R::Body: Send + Sync,
    <R::Response as Envelope>::Payload: Serialize,
{
    let route: R = serde_json::from_value(params).map_err(ErrorPayload::internal)?;
    let body: R::Body = serde_json::from_value(body).map_err(ErrorPayload::internal)?;
    let response = client.send(&route, &body).await?;
    serde_json::to_value(response).map_err(ErrorPayload::internal)
}
