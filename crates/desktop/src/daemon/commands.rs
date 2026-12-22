use client::{DEFAULT_CONTEXT, LocalDaemon, LocalStatus};
use tauri::{AppHandle, State};

use super::Remotes;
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
    daemon: State<'_, LocalDaemon>,
    remotes: State<'_, Remotes>,
) -> CommandResult<LocalStatus> {
    let status = daemon.start().await?;
    remotes.retry(DEFAULT_CONTEXT);
    Ok(status)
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
#[tracing::instrument(level = "debug", skip(remotes))]
pub async fn retry_remote(remotes: State<'_, Remotes>, name: String) -> CommandResult<()> {
    remotes.retry(&name);
    Ok(())
}
