use std::collections::BTreeMap;

use super::ErrorCode;

pub type Params = BTreeMap<&'static str, String>;

pub trait AppError: std::error::Error {
    type Code: ErrorCode;

    fn code(&self) -> Self::Code;

    fn params(&self) -> Params {
        Params::new()
    }
}
