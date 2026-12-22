use std::fmt;

use api::pairing::Fingerprint;
use api::protocol::Endpoint;
use serde::{Deserialize, Serialize};

pub const DEFAULT_CONTEXT: &str = "default";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Context {
    #[serde(skip)]
    pub name: String,
    pub endpoint: Endpoint,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<Credentials>,
}

impl Context {
    pub fn adhoc(name: String, endpoint: Endpoint) -> Self {
        Self {
            name,
            endpoint,
            credentials: None,
        }
    }
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    pub ca: Fingerprint,
    pub certificate: String,
    pub key: String,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("ca", &self.ca)
            .finish_non_exhaustive()
    }
}
