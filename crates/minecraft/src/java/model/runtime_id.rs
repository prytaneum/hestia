use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Vendor;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RuntimeId(String);

impl RuntimeId {
    pub fn managed(vendor: Vendor, key: impl fmt::Display) -> Self {
        Self(format!("{vendor}-{key}"))
    }

    pub fn custom(id: Uuid) -> Self {
        Self(format!("custom-{id}"))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn managed_parts(&self) -> Option<(Vendor, &str)> {
        let (vendor, key) = self.0.split_once('-')?;
        Some((vendor.parse().ok()?, key))
    }
}

impl fmt::Display for RuntimeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
