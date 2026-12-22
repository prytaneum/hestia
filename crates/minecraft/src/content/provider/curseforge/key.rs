use std::io::ErrorKind;
use std::path::PathBuf;
use ts_rs::TS;

use db::settings::Setting;
use db::{Database, Repository};
use serde::Serialize;

use crate::content::ContentError;
use crate::core::fs;

const SETTING: &str = "content.curseforge_key";
const BUILT_IN: Option<&str> = option_env!("HESTIA_CURSEFORGE_KEY");

#[derive(Clone)]
pub enum KeyStore {
    Database(Database),
    File(PathBuf),
}

#[derive(Debug, Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub built_in: bool,
    pub custom: bool,
}

impl KeyStore {
    async fn custom(&self) -> Result<Option<String>, ContentError> {
        let value = match self {
            Self::Database(db) => db
                .settings()
                .get(&SETTING.to_owned())
                .await?
                .map(|setting| setting.value),
            Self::File(path) => match tokio::fs::read_to_string(path).await {
                Ok(value) => Some(value.trim().to_owned()),
                Err(error) if error.kind() == ErrorKind::NotFound => None,
                Err(error) => return Err(ContentError::io(path)(error)),
            },
        };
        Ok(value.filter(|value| !value.is_empty()))
    }

    pub(super) async fn resolve(&self) -> Result<Option<String>, ContentError> {
        Ok(self
            .custom()
            .await?
            .or_else(|| BUILT_IN.filter(|key| !key.is_empty()).map(str::to_owned)))
    }

    pub(super) async fn status(&self) -> Result<KeyStatus, ContentError> {
        Ok(KeyStatus {
            built_in: BUILT_IN.is_some_and(|key| !key.is_empty()),
            custom: self.custom().await?.is_some(),
        })
    }

    pub(super) async fn store(&self, key: Option<&str>) -> Result<(), ContentError> {
        match (self, key) {
            (Self::Database(db), Some(value)) => {
                db.settings()
                    .upsert(&Setting {
                        key: SETTING.to_owned(),
                        value: value.to_owned(),
                    })
                    .await?;
            }
            (Self::Database(db), None) => {
                db.settings().delete(&SETTING.to_owned()).await?;
            }
            (Self::File(path), Some(value)) => fs::write_private(path, value.as_bytes())
                .await
                .map_err(ContentError::io(path))?,
            (Self::File(path), None) => match tokio::fs::remove_file(path).await {
                Err(error) if error.kind() != ErrorKind::NotFound => {
                    return Err(ContentError::io(path)(error));
                }
                _ => {}
            },
        }
        Ok(())
    }
}
