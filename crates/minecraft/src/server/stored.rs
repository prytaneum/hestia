use serde::Serialize;
use serde::de::DeserializeOwned;

use super::ServerError;

pub(super) fn encode(value: &impl Serialize) -> Result<String, ServerError> {
    serde_json::to_string(value).map_err(ServerError::Stored)
}

pub(super) fn decode<T: DeserializeOwned>(value: &str) -> Result<T, ServerError> {
    serde_json::from_str(value).map_err(ServerError::Stored)
}
