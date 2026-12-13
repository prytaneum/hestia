use std::path::PathBuf;

use minecraft::java::{Java, Release, Runtime, RuntimeId, Update, Vendor};
use tauri::{AppHandle, State};

use super::Installs;
use super::installs::Operation;
use super::status::InstallEvent;
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn runtimes(java: State<'_, Java>) -> CommandResult<Vec<Runtime>> {
    Ok(java.runtimes().await?)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn detect(java: State<'_, Java>) -> CommandResult<Vec<Runtime>> {
    Ok(java.detect().await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(java), err(level = "warn", Debug))]
pub async fn catalog(java: State<'_, Java>, major: u32) -> CommandResult<Vec<Release>> {
    Ok(java.catalog(major).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, installs), fields(%id))]
pub async fn install(
    app: AppHandle,
    installs: State<'_, Installs>,
    id: RuntimeId,
) -> CommandResult<()> {
    installs.start(&app, id, Operation::Install);
    Ok(())
}

#[tauri::command]
#[tracing::instrument(skip(app, installs), fields(%id))]
pub async fn update(
    app: AppHandle,
    installs: State<'_, Installs>,
    id: RuntimeId,
) -> CommandResult<()> {
    installs.start(&app, id, Operation::Update);
    Ok(())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn install_status(installs: State<'_, Installs>) -> CommandResult<Vec<InstallEvent>> {
    Ok(installs.statuses())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(installs), fields(%id))]
pub async fn install_dismiss(installs: State<'_, Installs>, id: RuntimeId) -> CommandResult<()> {
    installs.dismiss(&id);
    Ok(())
}

#[tauri::command]
#[tracing::instrument(skip(java), fields(%id), err(level = "warn", Debug))]
pub async fn remove_runtime(java: State<'_, Java>, id: RuntimeId) -> CommandResult<()> {
    Ok(java.remove(&id).await?)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn updates(java: State<'_, Java>) -> CommandResult<Vec<Update>> {
    Ok(java.updates().await?)
}

#[tauri::command]
#[tracing::instrument(skip(java), err(level = "warn", Debug))]
pub async fn add_custom(java: State<'_, Java>, path: PathBuf) -> CommandResult<Runtime> {
    Ok(java.add_custom(&path).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn vendor(java: State<'_, Java>) -> CommandResult<Vendor> {
    Ok(java.vendor().await?)
}

#[tauri::command]
#[tracing::instrument(skip(java), err(level = "warn", Debug))]
pub async fn set_vendor(java: State<'_, Java>, vendor: Vendor) -> CommandResult<()> {
    Ok(java.set_vendor(vendor).await?)
}
