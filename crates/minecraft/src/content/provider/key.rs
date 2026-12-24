use std::io::ErrorKind;
use std::path::PathBuf;
use ts_rs::TS;

use serde::Serialize;

use crate::content::ContentError;
use crate::core::fs;

pub(crate) struct ApiKey {
    path: PathBuf,
    built_in: Option<&'static str>,
    url: &'static str,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub built_in: bool,
    pub custom: bool,
    pub url: String,
}

impl ApiKey {
    pub(super) fn new(path: PathBuf, built_in: Option<&'static str>, url: &'static str) -> Self {
        Self {
            path,
            built_in: built_in.filter(|key| !key.is_empty()),
            url,
        }
    }

    pub(crate) async fn custom(&self) -> Result<Option<String>, ContentError> {
        match tokio::fs::read_to_string(&self.path).await {
            Ok(value) => Ok(Some(value.trim().to_owned()).filter(|value| !value.is_empty())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(ContentError::io(&self.path)(error)),
        }
    }

    pub(super) async fn resolve(&self) -> Result<Option<String>, ContentError> {
        Ok(self
            .custom()
            .await?
            .or_else(|| self.built_in.map(str::to_owned)))
    }

    pub(crate) async fn status(&self) -> Result<KeyStatus, ContentError> {
        Ok(KeyStatus {
            built_in: self.built_in.is_some(),
            custom: self.custom().await?.is_some(),
            url: self.url.to_owned(),
        })
    }

    pub(crate) async fn store(&self, key: Option<&str>) -> Result<(), ContentError> {
        let stored = match key {
            Some(key) => fs::write_private(&self.path, key.as_bytes()).await,
            None => tokio::fs::remove_file(&self.path).await,
        };
        match stored {
            Err(error) if key.is_some() || error.kind() != ErrorKind::NotFound => {
                Err(ContentError::io(&self.path)(error))
            }
            _ => Ok(()),
        }
    }
}
