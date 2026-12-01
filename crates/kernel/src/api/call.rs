use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::runtime::GuestError;

/// Never carries the value or serde's text, which can quote it: an argument is user data.
pub(super) fn arg<T: DeserializeOwned>(
    args: &mut impl Iterator<Item = Value>,
) -> Result<T, GuestError> {
    let value = args
        .next()
        .ok_or_else(|| GuestError::Invalid("a missing argument".into()))?;
    serde_json::from_value(value)
        .map_err(|_| GuestError::Invalid("an argument does not fit its type".into()))
}

pub(super) fn answer<T: Serialize>(outcome: Result<T, GuestError>) -> Result<Value, GuestError> {
    outcome.and_then(|value| {
        serde_json::to_value(value)
            .map_err(|_| GuestError::Failed("an answer cannot be encoded".into()))
    })
}

pub(super) fn plain<T: Serialize>(value: T) -> Result<Value, GuestError> {
    answer(Ok(value))
}
