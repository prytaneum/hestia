use minecraft::artwork::LauncherArt;
use minecraft::loader::Loaders;
use tauri::State;

use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(art, loaders), err(level = "warn", Debug))]
pub async fn hero(
    art: State<'_, LauncherArt>,
    loaders: State<'_, Loaders>,
    game: Option<String>,
) -> CommandResult<Option<String>> {
    let released = match &game {
        Some(game) => loaders.released(game).await.ok(),
        None => None,
    };
    Ok(art.hero(game.as_deref().zip(released)).await?)
}
