use std::collections::BTreeMap;

use super::{ErrorCode, ErrorPayload};

pub type Params = BTreeMap<&'static str, String>;

pub trait AppError: std::error::Error {
    type Code: ErrorCode;

    fn code(&self) -> Self::Code;

    fn params(&self) -> Params {
        Params::new()
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        None
    }
}
