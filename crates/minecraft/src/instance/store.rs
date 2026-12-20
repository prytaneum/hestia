use db::minecraft::MinecraftInstance;

use super::{Instance, InstanceError, InstanceIcon};
use crate::java::RuntimeId;
use crate::launch::client::Resolution;

pub(crate) fn to_row(instance: &Instance) -> Result<MinecraftInstance, InstanceError> {
    let jvm_args = instance
        .jvm_args
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| InstanceError::Internal(error.to_string()))?;
    Ok(MinecraftInstance {
        id: instance.id,
        name: instance.name.clone(),
        game_version: instance.game_version.clone(),
        loader: instance.loader.to_string(),
        loader_version: instance.loader_version.clone(),
        java_runtime: instance.java_runtime.as_ref().map(ToString::to_string),
        memory_max: instance.memory_max,
        jvm_args,
        width: instance.resolution.map(|resolution| resolution.width),
        height: instance.resolution.map(|resolution| resolution.height),
        created_at: instance.created_at,
        last_played_at: instance.last_played_at,
        icon: instance
            .icon
            .as_ref()
            .map(InstanceIcon::to_json)
            .transpose()?,
    })
}

pub(crate) fn from_row(row: MinecraftInstance) -> Result<Instance, InstanceError> {
    let loader = row.loader.parse().map_err(|_| {
        InstanceError::Internal(format!(
            "instance {} has unknown loader {}",
            row.id, row.loader
        ))
    })?;
    let jvm_args = row
        .jvm_args
        .as_deref()
        .map(serde_json::from_str)
        .transpose()
        .map_err(|error| InstanceError::Internal(error.to_string()))?;
    Ok(Instance {
        id: row.id,
        name: row.name,
        game_version: row.game_version,
        loader,
        loader_version: row.loader_version,
        java_runtime: row.java_runtime.map(RuntimeId::from_raw),
        memory_max: row.memory_max,
        jvm_args,
        resolution: row
            .width
            .zip(row.height)
            .map(|(width, height)| Resolution { width, height }),
        created_at: row.created_at,
        last_played_at: row.last_played_at,
        icon: row.icon.and_then(|icon| serde_json::from_str(&icon).ok()),
    })
}
