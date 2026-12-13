use common::pagination::{Page, Paginated};
use minecraft::auth::{Account, Auth};
use tauri::{AppHandle, State};
use uuid::Uuid;

use super::window;
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn auth_login(app: AppHandle, auth: State<'_, Auth>) -> CommandResult<Account> {
    let session = auth.begin_login().await?;
    let code = window::sign_in(&app, &session.url).await?;
    Ok(auth.finish_login(session, &code).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(auth), err(level = "warn", Debug))]
pub async fn auth_accounts(auth: State<'_, Auth>, page: Page) -> CommandResult<Paginated<Account>> {
    Ok(auth.accounts(page).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn auth_active_account(auth: State<'_, Auth>) -> CommandResult<Option<Account>> {
    Ok(auth.active_account().await?)
}

#[tauri::command]
#[tracing::instrument(skip(auth), fields(%id), err(level = "warn", Debug))]
pub async fn auth_set_active(auth: State<'_, Auth>, id: Uuid) -> CommandResult<()> {
    Ok(auth.set_active(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(auth), fields(%id), err(level = "warn", Debug))]
pub async fn auth_remove(auth: State<'_, Auth>, id: Uuid) -> CommandResult<()> {
    Ok(auth.remove(id).await?)
}
