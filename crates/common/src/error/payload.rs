use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{AppError, CommonErrorCode, ErrorCode};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ErrorPayload {
    pub code: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, String>,
    pub detail: String,
}

impl ErrorPayload {
    pub fn new(code: impl ErrorCode, detail: String) -> Self {
        Self {
            code: code.key(),
            params: BTreeMap::new(),
            detail,
        }
    }

    pub fn internal(error: impl std::fmt::Display) -> Self {
        Self::new(CommonErrorCode::Internal, error.to_string())
    }

    pub fn of(error: &impl AppError) -> Self {
        error.delegate().unwrap_or_else(|| Self {
            code: error.code().key(),
            params: error
                .params()
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
            detail: error.to_string(),
        })
    }
}

impl<E: AppError> From<E> for ErrorPayload {
    fn from(error: E) -> Self {
        Self::of(&error)
    }
}
