use std::path::PathBuf;

use minecraft::auth::Auth;
use minecraft::profiles::{PlayerLook, PlayerProfile, Profiles};
use minecraft::skins::{Skins, TextureFile, Variant, Wardrobe};
use tauri::State;
use uuid::Uuid;

use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(auth, skins), err(level = "warn", Debug))]
pub async fn wardrobe(
    auth: State<'_, Auth>,
    skins: State<'_, Skins>,
    account: Uuid,
) -> CommandResult<Wardrobe> {
    let token = auth.access_token(account).await?;
    Ok(skins.wardrobe(&token).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(skins), err(level = "warn", Debug))]
pub async fn read_texture(skins: State<'_, Skins>, path: PathBuf) -> CommandResult<TextureFile> {
    Ok(skins.read_texture(&path).await?)
}

#[tauri::command]
#[tracing::instrument(skip(auth, skins), err(level = "warn", Debug))]
pub async fn add_skin(
    auth: State<'_, Auth>,
    skins: State<'_, Skins>,
    account: Uuid,
    path: PathBuf,
    name: String,
    variant: Variant,
) -> CommandResult<Wardrobe> {
    let token = auth.access_token(account).await?;
    Ok(skins.add(&token, &path, &name, variant).await?)
}

#[tauri::command]
#[tracing::instrument(skip(auth, skins), err(level = "warn", Debug))]
pub async fn update_skin(
    auth: State<'_, Auth>,
    skins: State<'_, Skins>,
    account: Uuid,
    key: String,
    name: String,
    variant: Variant,
) -> CommandResult<Wardrobe> {
    let token = auth.access_token(account).await?;
    Ok(skins.update(&token, &key, &name, variant).await?)
}

#[tauri::command]
#[tracing::instrument(skip(auth, skins), err(level = "warn", Debug))]
pub async fn equip_skin(
    auth: State<'_, Auth>,
    skins: State<'_, Skins>,
    account: Uuid,
    key: String,
) -> CommandResult<Wardrobe> {
    let token = auth.access_token(account).await?;
    Ok(skins.equip(&token, &key).await?)
}

#[tauri::command]
#[tracing::instrument(skip(skins), err(level = "warn", Debug))]
pub async fn remove_skin(skins: State<'_, Skins>, key: String) -> CommandResult<()> {
    Ok(skins.remove(&key).await?)
}

#[tauri::command]
#[tracing::instrument(skip(auth, skins), err(level = "warn", Debug))]
pub async fn set_cape(
    auth: State<'_, Auth>,
    skins: State<'_, Skins>,
    account: Uuid,
    cape: Option<String>,
) -> CommandResult<Wardrobe> {
    let token = auth.access_token(account).await?;
    Ok(skins.set_cape(&token, cape.as_deref()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(profiles), err(level = "warn", Debug))]
pub async fn find_player(
    profiles: State<'_, Profiles>,
    name: String,
) -> CommandResult<Option<PlayerProfile>> {
    Ok(profiles.find(&name).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(profiles), err(level = "warn", Debug))]
pub async fn player_look(
    profiles: State<'_, Profiles>,
    uuid: Uuid,
) -> CommandResult<Option<PlayerLook>> {
    Ok(profiles.look(uuid).await?)
}
