use std::path::PathBuf;
use std::time::Duration;

use common::http::Client;
use serde::de::DeserializeOwned;

use crate::cache::{self, FetchError};
use crate::java::{JavaError, Vendor};

pub(crate) struct Cache {
    vendor: Vendor,
    inner: cache::Cache,
}

impl Cache {
    pub(crate) fn new(vendor: Vendor, dir: PathBuf, http: Client) -> Self {
        Self {
            vendor,
            inner: cache::Cache::new(dir, http),
        }
    }

    pub(crate) async fn json<T: DeserializeOwned>(
        &self,
        url: &str,
        name: &str,
        ttl: Option<Duration>,
    ) -> Result<T, JavaError> {
        self.inner
            .json(url, name, ttl)
            .await
            .map_err(|error| self.error(error))
    }

    fn error(&self, error: FetchError) -> JavaError {
        let vendor = self.vendor;
        match error {
            FetchError::Network(source) => JavaError::Network { vendor, source },
            FetchError::Service { status, body } => JavaError::Service {
                vendor,
                status,
                body,
            },
            FetchError::InvalidResponse(source) => JavaError::InvalidResponse { vendor, source },
        }
    }
}
