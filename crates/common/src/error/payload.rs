use serde::Serialize;

use super::{AppError, CommonErrorCode, ErrorCode, Params};

#[derive(Debug, Clone, Serialize)]
pub struct ErrorPayload {
    pub code: String,
    #[serde(skip_serializing_if = "Params::is_empty")]
    pub params: Params,
    pub detail: String,
}

impl ErrorPayload {
    pub fn new(code: impl ErrorCode, detail: String) -> Self {
        Self {
            code: code.key(),
            params: Params::new(),
            detail,
        }
    }

    pub fn internal(error: impl std::fmt::Display) -> Self {
        Self::new(CommonErrorCode::Internal, error.to_string())
    }

    pub fn of(error: &impl AppError) -> Self {
        error.delegate().unwrap_or_else(|| Self {
            code: error.code().key(),
            params: error.params(),
            detail: error.to_string(),
        })
    }
}

impl<E: AppError> From<E> for ErrorPayload {
    fn from(error: E) -> Self {
        Self::of(&error)
    }
}
