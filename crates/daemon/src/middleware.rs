use axum::extract::{ConnectInfo, Request, State};
use axum::middleware::Next;
use axum::response::Response;

use crate::error::{ApiError, RequestError};
use crate::listener::Peer;
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Public,
    Paired,
    Local,
}

pub async fn local(
    ConnectInfo(peer): ConnectInfo<Peer>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    match peer {
        Peer::Local => Ok(next.run(request).await),
        Peer::Remote { .. } => Err(RequestError::LocalOnly.into()),
    }
}

pub async fn paired(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<Peer>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    if let Peer::Remote { addr, client } = peer {
        let paired = client.is_some_and(|fingerprint| {
            state
                .remote()
                .is_ok_and(|remote| remote.clients().contains(&fingerprint))
        });
        if !paired {
            tracing::debug!(%addr, path = request.uri().path(), "rejected unpaired client");
            return Err(RequestError::Unauthenticated.into());
        }
    }
    Ok(next.run(request).await)
}
