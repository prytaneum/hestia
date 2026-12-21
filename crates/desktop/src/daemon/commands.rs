use client::{LocalDaemon, LocalStatus};
use tauri::State;

use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(daemon), err(level = "warn", Debug))]
pub async fn daemon_status(daemon: State<'_, LocalDaemon>) -> CommandResult<LocalStatus> {
    Ok(daemon.status().await?)
}

#[tauri::command]
#[tracing::instrument(skip(daemon), err(level = "warn", Debug))]
pub async fn start_daemon(daemon: State<'_, LocalDaemon>) -> CommandResult<LocalStatus> {
    Ok(daemon.start().await?)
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
