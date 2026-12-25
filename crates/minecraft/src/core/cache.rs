use std::path::{Path, PathBuf};
use std::time::Duration;

use common::http::{Client, send_with_retry};
use serde::de::DeserializeOwned;

use super::fs;

#[derive(Debug, thiserror::Error)]
pub(crate) enum FetchError {
    #[error(transparent)]
    Network(reqwest::Error),
    #[error("status {status}: {body}")]
    Service { status: u16, body: String },
    #[error(transparent)]
    InvalidResponse(serde_json::Error),
}

#[derive(Clone)]
pub(crate) struct Cache {
    dir: PathBuf,
    http: Client,
}

impl Cache {
    pub(crate) fn new(dir: PathBuf, http: Client) -> Self {
        Self { dir, http }
    }

    pub(crate) fn join(&self, dir: &str) -> Self {
        Self {
            dir: self.dir.join(dir),
            http: self.http.clone(),
        }
    }

    #[tracing::instrument(level = "debug", skip(self), fields(dir = %self.dir.display()))]
    pub(crate) async fn json<T: DeserializeOwned>(
        &self,
        url: &str,
        name: &str,
        ttl: Option<Duration>,
    ) -> Result<T, FetchError> {
        self.load(url, name, ttl, |bytes| {
            serde_json::from_slice(bytes).map_err(|source| {
                tracing::warn!(%source, "invalid response");
                FetchError::InvalidResponse(source)
            })
        })
        .await
    }

    #[tracing::instrument(level = "debug", skip(self), fields(dir = %self.dir.display()))]
    pub(crate) async fn text(
        &self,
        url: &str,
        name: &str,
        ttl: Option<Duration>,
    ) -> Result<String, FetchError> {
        self.load(url, name, ttl, |bytes| {
            Ok(String::from_utf8_lossy(bytes).into_owned())
        })
        .await
    }

    async fn load<T>(
        &self,
        url: &str,
        name: &str,
        ttl: Option<Duration>,
        parse: impl Fn(&[u8]) -> Result<T, FetchError>,
    ) -> Result<T, FetchError> {
        let path = self.dir.join(name);
        let stored = async || parse(&tokio::fs::read(&path).await.ok()?).ok();
        if is_fresh(&path, ttl).await
            && let Some(value) = stored().await
        {
            tracing::debug!("served from cache");
            return Ok(value);
        }

        let bytes = match self.fetch(url).await {
            Ok(bytes) => bytes,
            Err(error) => {
                return match stored().await {
                    Some(value) => {
                        tracing::warn!(%error, "fetch failed, serving stale cache");
                        Ok(value)
                    }
                    None => Err(error),
                };
            }
        };

        let value = parse(&bytes)?;
        if let Err(error) = fs::write_atomic(&path, &bytes).await {
            tracing::warn!(path = %path.display(), %error, "failed to write cache");
        }
        tracing::debug!(bytes = bytes.len(), "fetched and cached");
        Ok(value)
    }

    #[tracing::instrument(level = "debug", skip(self), fields(dir = %self.dir.display()))]
    pub(crate) async fn bytes(&self, url: &str, name: &str) -> Result<Vec<u8>, FetchError> {
        let path = self.dir.join(name);
        if let Ok(bytes) = tokio::fs::read(&path).await {
            return Ok(bytes);
        }
        let bytes = self.fetch(url).await?;
        if let Err(error) = fs::write_atomic(&path, &bytes).await {
            tracing::warn!(path = %path.display(), %error, "failed to write cache");
        }
        Ok(bytes)
    }

    async fn fetch(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        let response = send_with_retry(self.http.get(url))
            .await
            .map_err(FetchError::Network)?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(FetchError::Service {
                status: status.as_u16(),
                body,
            });
        }
        Ok(response
            .bytes()
            .await
            .map_err(FetchError::Network)?
            .to_vec())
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
