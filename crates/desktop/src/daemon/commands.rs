use std::path::PathBuf;

use client::{DEFAULT_CONTEXT, LocalBinary, LocalDaemon, LocalStatus};
use serde_json::Value;
use tauri::{AppHandle, State};

use super::Remotes;
use super::gateway::Gateway;
use super::remotes::Remote;
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(daemon), err(level = "warn", Debug))]
pub async fn daemon_status(daemon: State<'_, LocalDaemon>) -> CommandResult<LocalStatus> {
    Ok(daemon.status().await?)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn start_daemon(
    app: AppHandle,
    daemon: State<'_, LocalDaemon>,
    remotes: State<'_, Remotes>,
) -> CommandResult<LocalStatus> {
    let status = daemon.start().await?;
    remotes.retry(&app, DEFAULT_CONTEXT);
    Ok(status)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn restart_daemon(
    app: AppHandle,
    daemon: State<'_, LocalDaemon>,
    remotes: State<'_, Remotes>,
) -> CommandResult<LocalStatus> {
    let status = daemon.restart().await?;
    remotes.retry(&app, DEFAULT_CONTEXT);
    Ok(status)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(daemon), err(level = "warn", Debug))]
pub async fn daemon_binary(daemon: State<'_, LocalDaemon>) -> CommandResult<Option<LocalBinary>> {
    Ok(daemon.binary()?)
}

#[tauri::command]
#[tracing::instrument(skip(daemon), err(level = "warn", Debug))]
pub async fn set_daemon_binary(
    daemon: State<'_, LocalDaemon>,
    path: Option<PathBuf>,
) -> CommandResult<Option<LocalBinary>> {
    daemon.set_binary(path.as_deref()).await?;
    Ok(daemon.binary()?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(daemon), err(level = "warn", Debug))]
pub async fn daemon_autostart(daemon: State<'_, LocalDaemon>) -> CommandResult<bool> {
    Ok(daemon.autostart()?)
}

#[tauri::command]
#[tracing::instrument(skip(daemon), err(level = "warn", Debug))]
pub async fn set_daemon_autostart(daemon: State<'_, LocalDaemon>, on: bool) -> CommandResult<()> {
    Ok(daemon.set_autostart(on)?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn remotes(app: AppHandle, remotes: State<'_, Remotes>) -> CommandResult<Vec<Remote>> {
    Ok(remotes.list(&app)?)
}

#[tauri::command]
#[tracing::instrument(skip(app, remotes, token), err(level = "warn", Debug))]
pub async fn connect_remote(
    app: AppHandle,
    remotes: State<'_, Remotes>,
    name: String,
    address: String,
    token: String,
) -> CommandResult<()> {
    Ok(remotes.connect(&app, name, &address, &token).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn disconnect_remote(remotes: State<'_, Remotes>, name: String) -> CommandResult<()> {
    Ok(remotes.disconnect(&name)?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(app, remotes))]
pub async fn retry_remote(
    app: AppHandle,
    remotes: State<'_, Remotes>,
    name: String,
) -> CommandResult<()> {
    remotes.retry(&app, &name);
    Ok(())
}

#[tauri::command]
#[tracing::instrument(
    level = "debug",
    skip(remotes, gateway, params, body),
    err(level = "warn", Debug)
)]
pub async fn request(
    remotes: State<'_, Remotes>,
    gateway: State<'_, Gateway>,
    remote: String,
    route: String,
    params: Value,
    body: Value,
) -> CommandResult<Value> {
    let client = remotes.client(&remote)?;
    gateway.send(client, &route, params, body).await
}
