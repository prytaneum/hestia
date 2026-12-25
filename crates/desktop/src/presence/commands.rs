use tauri::State;

use super::settings::{Presence, PresenceInfo, PresenceSettings};
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn presence(presence: State<'_, Presence>) -> CommandResult<PresenceInfo> {
    Ok(presence.info())
}

#[tauri::command]
#[tracing::instrument(skip(presence), err(level = "warn", Debug))]
pub async fn set_presence(
    presence: State<'_, Presence>,
    settings: PresenceSettings,
) -> CommandResult<()> {
    presence.save(settings).await
}
