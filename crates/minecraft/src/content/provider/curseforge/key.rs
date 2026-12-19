use db::settings::Setting;
use db::{Database, Repository};
use serde::Serialize;

use crate::content::ContentError;

const SETTING: &str = "content.curseforge_key";
const BUILT_IN: Option<&str> = option_env!("HESTIA_CURSEFORGE_KEY");

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyStatus {
    pub built_in: bool,
    pub custom: bool,
}

pub(super) async fn custom(db: &Database) -> Result<Option<String>, ContentError> {
    Ok(db
        .settings()
        .get(&SETTING.to_owned())
        .await?
        .map(|setting| setting.value)
        .filter(|value| !value.is_empty()))
}

pub(super) async fn resolve(db: &Database) -> Result<Option<String>, ContentError> {
    Ok(custom(db)
        .await?
        .or_else(|| BUILT_IN.filter(|key| !key.is_empty()).map(str::to_owned)))
}

pub(super) async fn status(db: &Database) -> Result<KeyStatus, ContentError> {
    Ok(KeyStatus {
        built_in: BUILT_IN.is_some_and(|key| !key.is_empty()),
        custom: custom(db).await?.is_some(),
    })
}

pub(super) async fn store(db: &Database, key: Option<&str>) -> Result<(), ContentError> {
    match key {
        Some(value) => {
            db.settings()
                .upsert(&Setting {
                    key: SETTING.to_owned(),
                    value: value.to_owned(),
                })
                .await?;
        }
        None => {
            db.settings().delete(&SETTING.to_owned()).await?;
        }
    }
    Ok(())
}
