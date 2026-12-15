use db::settings::Setting;
use db::{Database, Repository};
use serde::de::DeserializeOwned;

use super::InstanceError;
use crate::launch::client::Resolution;

const MEMORY_MAX: &str = "launch.memory_max";
const JVM_ARGS: &str = "launch.jvm_args";
const RESOLUTION: &str = "launch.resolution";
const DEFAULT_MEMORY_MAX: u32 = 2048;

pub(super) struct LaunchDefaults {
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub resolution: Option<Resolution>,
}

pub(super) async fn defaults(db: &Database) -> Result<LaunchDefaults, InstanceError> {
    Ok(LaunchDefaults {
        memory_max: read(db, MEMORY_MAX).await?.unwrap_or(DEFAULT_MEMORY_MAX),
        jvm_args: read(db, JVM_ARGS).await?.unwrap_or_default(),
        resolution: read(db, RESOLUTION).await?,
    })
}

async fn read<T: DeserializeOwned>(db: &Database, key: &str) -> Result<Option<T>, InstanceError> {
    let Some(Setting { value, .. }) = db.settings().get(&key.to_owned()).await? else {
        return Ok(None);
    };
    Ok(serde_json::from_str(&value)
        .inspect_err(|error| tracing::warn!(key, %error, "invalid launch setting, using default"))
        .ok())
}
