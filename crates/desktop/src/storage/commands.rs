use std::path::PathBuf;

use common::error::ErrorPayload;
use serde::Serialize;
use storage::relocate::{self, RelocateMode};
use storage::{Layout, Source};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use super::Storage;
use super::relocation::MoveStatus;
use crate::command::CommandResult;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    home: PathBuf,
    source: Source,
    default_home: PathBuf,
    relocation: Option<RelocationInfo>,
}

#[derive(Serialize)]
pub struct RelocationInfo {
    from: PathBuf,
    to: PathBuf,
}

#[tauri::command]
pub async fn storage_info(storage: State<'_, Storage>) -> CommandResult<StorageInfo> {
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
    })
}

#[tauri::command]
pub async fn storage_size(storage: State<'_, Storage>) -> CommandResult<u64> {
    let layout = Layout::new(&storage.home);
    tauri::async_runtime::spawn_blocking(move || relocate::size(&layout))
        .await
        .map_err(ErrorPayload::internal)?
        .map_err(Into::into)
}

#[tauri::command]
pub async fn storage_relocate(
    app: AppHandle,
    storage: State<'_, Storage>,
    path: PathBuf,
    mode: RelocateMode,
) -> CommandResult<()> {
    Ok(storage.relocate(&app, &path, mode)?)
}

#[tauri::command]
pub async fn storage_reset(
    app: AppHandle,
    storage: State<'_, Storage>,
    mode: RelocateMode,
) -> CommandResult<()> {
    let target = storage.roots.default_home().to_owned();
    Ok(storage.relocate(&app, &target, mode)?)
}

#[tauri::command]
pub async fn storage_move_status(storage: State<'_, Storage>) -> CommandResult<Option<MoveStatus>> {
    Ok(storage
        .relocation
        .as_ref()
        .map(|relocation| relocation.status()))
}

#[tauri::command]
pub async fn storage_open(app: AppHandle, storage: State<'_, Storage>) -> CommandResult<()> {
    app.opener()
        .open_path(storage.home.to_string_lossy(), None::<&str>)
        .map_err(ErrorPayload::internal)
}

#[tauri::command]
pub async fn storage_restart(app: AppHandle) {
    app.restart();
}
