//! The rules a settable key's value is checked against.

use minecraft::launch::jvm::parse_jvm_args;
use proto::entry::{KeyKind, KeyRule};
use proto::error::{ErrorInfo, Reason};

use super::jvm::normalize_memory;

pub(crate) fn rule(key: &str, kind: KeyKind) -> KeyRule {
    KeyRule {
        key: key.to_string(),
        kind,
    }
}

pub(crate) fn invalid(key: &str) -> impl FnOnce(Reason) -> ErrorInfo + '_ {
    move |reason| ErrorInfo::ConfigInvalid {
        key: key.to_string(),
        reason,
    }
}

pub(crate) fn validate(kind: &KeyKind, value: &str) -> Result<(), Reason> {
    match kind {
        KeyKind::Boolean => match value.to_ascii_lowercase().as_str() {
            "true" | "false" => Ok(()),
            _ => Err(Reason::NotBoolean),
        },
        KeyKind::Integer { min, max } => {
            let number: i64 = value.parse().map_err(|_| Reason::NotWholeNumber)?;
            if (*min..=*max).contains(&number) {
                Ok(())
            } else {
                Err(Reason::OutOfRange {
                    min: *min,
                    max: *max,
                })
            }
        }
        KeyKind::Choice { values } => {
            if values.iter().any(|v| v == value) {
                Ok(())
            } else {
                Err(Reason::NotOneOf {
                    values: values.clone(),
                })
            }
        }
        KeyKind::Memory => normalize_memory(value).map(drop),
        KeyKind::JvmArgs => parse_jvm_args(value).map(drop),
    }
}
