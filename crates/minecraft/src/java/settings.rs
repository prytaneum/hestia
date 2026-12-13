use db::settings::Setting;
use db::{Database, Repository};

use super::{JavaError, Vendor};

const KEY: &str = "java.vendor";

pub(crate) async fn vendor(db: &Database) -> Result<Vendor, JavaError> {
    let Some(setting) = db.settings().get(&KEY.to_owned()).await? else {
        return Ok(Vendor::default());
    };
    Ok(setting.value.parse().unwrap_or_else(|_| {
        tracing::warn!(value = %setting.value, "unknown java vendor setting, using default");
        Vendor::default()
    }))
}

pub(crate) async fn set_vendor(db: &Database, vendor: Vendor) -> Result<(), JavaError> {
    db.settings()
        .upsert(&Setting {
            key: KEY.to_owned(),
            value: vendor.to_string(),
        })
        .await?;
    tracing::info!(%vendor, "java vendor preference saved");
    Ok(())
}
