use std::path::{Path, PathBuf};
use std::time::Duration;

use common::http::{Client, send_with_retry};
use serde::de::DeserializeOwned;
use uuid::Uuid;

use crate::java::{JavaError, Vendor};

pub(crate) struct Cache {
    vendor: Vendor,
    dir: PathBuf,
    http: Client,
}

impl Cache {
    pub(crate) fn new(vendor: Vendor, dir: PathBuf, http: Client) -> Self {
        Self { vendor, dir, http }
    }

    #[tracing::instrument(level = "debug", skip(self), fields(vendor = %self.vendor))]
    pub(crate) async fn json<T: DeserializeOwned>(
        &self,
        url: &str,
        name: &str,
        ttl: Option<Duration>,
    ) -> Result<T, JavaError> {
        let path = self.dir.join(name);
        if is_fresh(&path, ttl).await
            && let Some(value) = self.read(&path).await
        {
            tracing::debug!("served from cache");
            return Ok(value);
        }

        let bytes = match self.fetch(url).await {
            Ok(bytes) => bytes,
            Err(error) => {
                return match self.read(&path).await {
                    Some(value) => {
                        tracing::warn!(%error, "fetch failed, serving stale cache");
                        Ok(value)
                    }
                    None => Err(error),
                };
            }
        };

        let value = serde_json::from_slice(&bytes).map_err(|source| {
            tracing::warn!(%source, "invalid catalog response");
            JavaError::InvalidResponse {
                vendor: self.vendor,
                source,
            }
        })?;
        if let Err(error) = store(&path, &bytes).await {
            tracing::warn!(path = %path.display(), %error, "failed to write catalog cache");
        }
        tracing::debug!(bytes = bytes.len(), "fetched and cached");
        Ok(value)
    }

    async fn fetch(&self, url: &str) -> Result<Vec<u8>, JavaError> {
        let network = |source| JavaError::Network {
            vendor: self.vendor,
            source,
        };
        let response = send_with_retry(self.http.get(url)).await.map_err(network)?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(JavaError::Service {
                vendor: self.vendor,
                status: status.as_u16(),
                body,
            });
        }
        Ok(response.bytes().await.map_err(network)?.to_vec())
    }

    async fn read<T: DeserializeOwned>(&self, path: &Path) -> Option<T> {
        let bytes = tokio::fs::read(path).await.ok()?;
        serde_json::from_slice(&bytes)
            .inspect_err(|error| {
                tracing::warn!(path = %path.display(), %error, "discarding corrupt cache entry");
            })
            .ok()
    }
}

async fn is_fresh(path: &Path, ttl: Option<Duration>) -> bool {
    let Ok(metadata) = tokio::fs::metadata(path).await else {
        return false;
    };
    let Some(ttl) = ttl else {
        return true;
    };
    metadata
        .modified()
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .is_some_and(|age| age < ttl)
}

async fn store(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    let mut staged = path.as_os_str().to_owned();
    staged.push(format!(".{}.tmp", Uuid::new_v4()));
    tokio::fs::write(&staged, bytes).await?;
    tokio::fs::rename(&staged, path).await
}
