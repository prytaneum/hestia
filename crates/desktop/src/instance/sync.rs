use minecraft::content::Content;
use minecraft::instance::{InstanceSync, Instances, SharedOption, SyncKind, SyncStatus};
use tauri::State;
use uuid::Uuid;

use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn sync_status(instances: State<'_, Instances>) -> CommandResult<Vec<SyncStatus>> {
    Ok(instances.sync_status().await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), err(level = "warn", Debug))]
pub async fn sync_sources(
    instances: State<'_, Instances>,
    kind: SyncKind,
) -> CommandResult<Vec<Uuid>> {
    Ok(instances.sync_sources(kind).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, content), err(level = "warn", Debug))]
pub async fn enable_sync(
    instances: State<'_, Instances>,
    kind: SyncKind,
    source: Option<Uuid>,
    content: State<'_, Content>,
) -> CommandResult<()> {
    Ok(instances.enable_sync(kind, source, &content).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances), err(level = "warn", Debug))]
pub async fn disable_sync(instances: State<'_, Instances>, kind: SyncKind) -> CommandResult<()> {
    Ok(instances.disable_sync(kind).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), err(level = "warn", Debug))]
pub async fn instance_sync(
    instances: State<'_, Instances>,
    id: Uuid,
) -> CommandResult<Vec<InstanceSync>> {
    Ok(instances.instance_sync(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances), err(level = "warn", Debug))]
pub async fn set_instance_sync(
    instances: State<'_, Instances>,
    id: Uuid,
    kind: SyncKind,
    included: bool,
) -> CommandResult<()> {
    Ok(instances.set_instance_sync(id, kind, included).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn shared_options(instances: State<'_, Instances>) -> CommandResult<Vec<SharedOption>> {
    Ok(instances.shared_options().await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances), err(level = "warn", Debug))]
pub async fn set_shared_option(
    instances: State<'_, Instances>,
    key: String,
    value: String,
) -> CommandResult<()> {
    Ok(instances.set_shared_option(&key, value).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances), err(level = "warn", Debug))]
pub async fn set_option_synced(
    instances: State<'_, Instances>,
    key: String,
    synced: bool,
) -> CommandResult<()> {
    Ok(instances.set_option_synced(key, synced).await?)
}
