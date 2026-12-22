use api::protocol::ErrorEnvelope;
use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use common::error::AppError;
use common::error::ErrorCode;
use common::error::ErrorPayload;

use crate::DaemonError;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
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
    #[error(transparent)]
    Internal(#[from] DaemonError),
}

impl AppError for ApiError {
    type Code = ApiErrorCode;

    fn code(&self) -> ApiErrorCode {
        match self {
            Self::InvalidRequest(_) => ApiErrorCode::InvalidRequest,
            Self::UnknownRoute => ApiErrorCode::UnknownRoute,
            Self::MethodNotAllowed => ApiErrorCode::MethodNotAllowed,
            Self::RemoteDisabled => ApiErrorCode::RemoteDisabled,
            Self::InvalidToken => ApiErrorCode::InvalidToken,
            Self::Unauthenticated => ApiErrorCode::Unauthenticated,
            Self::LocalOnly => ApiErrorCode::LocalOnly,
            Self::InvalidCsr(_) => ApiErrorCode::InvalidCsr,
            Self::InvalidClientName => ApiErrorCode::InvalidClientName,
            Self::UnknownClient(_) => ApiErrorCode::UnknownClient,
            Self::Internal(_) => ApiErrorCode::Internal,
        }
    }
}

impl ApiError {
    fn status(&self) -> StatusCode {
        match self.code() {
            ApiErrorCode::InvalidRequest
            | ApiErrorCode::InvalidCsr
            | ApiErrorCode::InvalidClientName => StatusCode::BAD_REQUEST,
            ApiErrorCode::UnknownRoute | ApiErrorCode::UnknownClient => StatusCode::NOT_FOUND,
            ApiErrorCode::MethodNotAllowed => StatusCode::METHOD_NOT_ALLOWED,
            ApiErrorCode::Unauthenticated => StatusCode::UNAUTHORIZED,
            ApiErrorCode::InvalidToken | ApiErrorCode::LocalOnly => StatusCode::FORBIDDEN,
            ApiErrorCode::RemoteDisabled => StatusCode::CONFLICT,
            ApiErrorCode::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ApiErrorCode {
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

impl ErrorCode for ApiErrorCode {
    const DOMAIN: &'static str = "daemon";
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = self.status();
        if status.is_server_error() {
            tracing::error!(error = %self, "request failed");
        }
        let error = ErrorEnvelope {
            error: ErrorPayload::of(&self),
        };
        (status, Json(error)).into_response()
    }
}
