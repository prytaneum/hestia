use std::fmt::Display;
use std::io;
use std::path::PathBuf;

use api::protocol::{Endpoint, ErrorEnvelope};
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use common::error::{AppError, ErrorCode, ErrorKind, ErrorPayload};
use db::DbError;
use storage::StorageError;

#[derive(Debug, thiserror::Error)]
pub enum DaemonError {
    #[error("another daemon is already listening on {0}")]
    AlreadyRunning(String),
    #[error("another daemon is already using {0}")]
    HomeInUse(String),
    #[error("{0} cannot be listened on by this platform's daemon")]
    UnsupportedHost(Endpoint),
    #[error("invalid file {path}: {source}")]
    File {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("http client: {0}")]
    Http(#[from] reqwest::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("certificate: {0}")]
    Certificate(#[from] rcgen::Error),
    #[error("tls: {0}")]
    Tls(#[from] rustls::Error),
    #[error("{target}: {source}")]
    Io {
        target: String,
        #[source]
        source: io::Error,
    },
}

impl DaemonError {
    pub(crate) fn io(target: impl Display) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::Io {
            target: target.to_string(),
            source,
        }
    }
}

#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    payload: ErrorPayload,
}

impl ApiError {
    pub fn method_not_allowed() -> Self {
        Self {
            status: StatusCode::METHOD_NOT_ALLOWED,
            ..RequestError::MethodNotAllowed.into()
        }
    }
}

impl<E: AppError> From<E> for ApiError {
    fn from(error: E) -> Self {
        let status = match error.kind() {
            ErrorKind::Invalid => StatusCode::BAD_REQUEST,
            ErrorKind::NotFound => StatusCode::NOT_FOUND,
            ErrorKind::Conflict => StatusCode::CONFLICT,
            ErrorKind::Unauthenticated => StatusCode::UNAUTHORIZED,
            ErrorKind::Forbidden => StatusCode::FORBIDDEN,
            ErrorKind::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self {
            status,
            payload: ErrorPayload::of(&error),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if self.status.is_server_error() {
            tracing::error!(error = %self.payload.detail, "request failed");
        }
        let error = ErrorEnvelope {
            error: self.payload,
        };
        (self.status, Json(error)).into_response()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum RequestError {
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("no route matches this path")]
    UnknownRoute,
    #[error("this route does not accept this method")]
    MethodNotAllowed,
    #[error("remote access is disabled: no tcp host is configured")]
    RemoteDisabled,
    #[error("the join token is invalid or expired")]
    InvalidToken,
    #[error("remote clients must present a paired certificate")]
    Unauthenticated,
    #[error("this request is only accepted on the local socket")]
    LocalOnly,
    #[error("invalid certificate signing request: {0}")]
    InvalidCsr(#[source] rcgen::Error),
    #[error("client names must be 1 to 64 printable characters")]
    InvalidClientName,
    #[error("no paired client has id {0}")]
    UnknownClient(String),
}

impl AppError for RequestError {
    type Code = DaemonErrorCode;

    fn code(&self) -> DaemonErrorCode {
        match self {
            Self::InvalidRequest(_) => DaemonErrorCode::InvalidRequest,
            Self::UnknownRoute => DaemonErrorCode::UnknownRoute,
            Self::MethodNotAllowed => DaemonErrorCode::MethodNotAllowed,
            Self::RemoteDisabled => DaemonErrorCode::RemoteDisabled,
            Self::InvalidToken => DaemonErrorCode::InvalidToken,
            Self::Unauthenticated => DaemonErrorCode::Unauthenticated,
            Self::LocalOnly => DaemonErrorCode::LocalOnly,
            Self::InvalidCsr(_) => DaemonErrorCode::InvalidCsr,
            Self::InvalidClientName => DaemonErrorCode::InvalidClientName,
            Self::UnknownClient(_) => DaemonErrorCode::UnknownClient,
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::InvalidRequest(_)
            | Self::MethodNotAllowed
            | Self::InvalidCsr(_)
            | Self::InvalidClientName => ErrorKind::Invalid,
            Self::UnknownRoute | Self::UnknownClient(_) => ErrorKind::NotFound,
            Self::RemoteDisabled => ErrorKind::Conflict,
            Self::Unauthenticated => ErrorKind::Unauthenticated,
            Self::InvalidToken | Self::LocalOnly => ErrorKind::Forbidden,
        }
    }
}

impl AppError for DaemonError {
    type Code = DaemonErrorCode;

    fn code(&self) -> DaemonErrorCode {
        DaemonErrorCode::Internal
    }
}

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum DaemonErrorCode {
    InvalidRequest,
    UnknownRoute,
    MethodNotAllowed,
    RemoteDisabled,
    InvalidToken,
    Unauthenticated,
    LocalOnly,
    InvalidCsr,
    InvalidClientName,
    UnknownClient,
    Internal,
}

impl ErrorCode for DaemonErrorCode {
    const DOMAIN: &'static str = "daemon";
}
