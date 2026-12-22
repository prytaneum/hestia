use std::path::PathBuf;
use ts_rs::TS;

use common::error::ErrorPayload;
use serde::Serialize;
use storage::relocate::{self, RelocateMode};
use storage::{Layout, Source, StorageError};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use super::Storage;
use super::relocation::MoveStatus;
use super::scheduled::Scheduled;
use crate::command::CommandResult;
use crate::instance::Processes;

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    home: PathBuf,
    source: Source,
    default_home: PathBuf,
    relocation: Option<RelocationInfo>,
    scheduled: Option<Scheduled>,
}

#[derive(Serialize, TS)]
#[ts(rename = "Relocation")]
pub struct RelocationInfo {
    from: PathBuf,
    to: PathBuf,
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn info(storage: State<'_, Storage>) -> CommandResult<StorageInfo> {
    Ok(StorageInfo {
        home: storage.home.clone(),
        source: storage.source,
        default_home: storage.roots.default_home().to_owned(),
        relocation: storage
            .relocation
            .as_ref()
            .map(|relocation| RelocationInfo {
                from: relocation.from().to_owned(),
                to: relocation.to().to_owned(),
            }),
        scheduled: storage.scheduled(),
    })
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn size(storage: State<'_, Storage>) -> CommandResult<u64> {
    let layout = Layout::new(&storage.home);
    tauri::async_runtime::spawn_blocking(move || relocate::size(&layout))
        .await
        .map_err(ErrorPayload::internal)?
        .map_err(Into::into)
}

#[tauri::command]
#[tracing::instrument(skip(app, storage), err(level = "warn", Debug))]
pub async fn relocate(
    app: AppHandle,
    storage: State<'_, Storage>,
    path: PathBuf,
    mode: RelocateMode,
) -> CommandResult<()> {
    ensure_idle(&app)?;
    storage.relocate(&path, mode).await
}

#[tauri::command]
#[tracing::instrument(skip(app, storage), err(level = "warn", Debug))]
pub async fn reset(
    app: AppHandle,
    storage: State<'_, Storage>,
    mode: RelocateMode,
) -> CommandResult<()> {
    ensure_idle(&app)?;
    let target = storage.roots.default_home().to_owned();
    storage.relocate(&target, mode).await
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn move_status(storage: State<'_, Storage>) -> CommandResult<Option<MoveStatus>> {
    Ok(storage
        .relocation
        .as_ref()
        .map(|relocation| relocation.status()))
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn open(app: AppHandle, storage: State<'_, Storage>) -> CommandResult<()> {
    app.opener()
        .open_path(storage.home.to_string_lossy(), None::<&str>)
        .map_err(ErrorPayload::internal)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn restart(app: AppHandle) -> CommandResult<()> {
    ensure_idle(&app)?;
    tracing::info!("restart requested");
    app.restart();
}

fn ensure_idle(app: &AppHandle) -> Result<(), StorageError> {
    if app
        .try_state::<Processes>()
        .is_some_and(|processes| processes.any_active())
    {
        return Err(StorageError::Busy);
    }
    Ok(())
}
