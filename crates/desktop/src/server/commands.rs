use std::path::PathBuf;

use api::content::{ImportedContent, UploadContent};
use common::error::ErrorPayload;
use storage::Layout;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use crate::command::CommandResult;
use crate::daemon::Remotes;
use crate::storage::Storage;

#[tauri::command]
#[tracing::instrument(skip(app, storage), err(level = "warn", Debug))]
pub async fn open_server_folder(
    app: AppHandle,
    storage: State<'_, Storage>,
    server: Uuid,
) -> CommandResult<()> {
    let dir = Layout::new(storage.home())
        .servers()
        .join(server.to_string());
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(ErrorPayload::internal)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn import_server_content(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    path: PathBuf,
) -> CommandResult<ImportedContent> {
    let name = path
        .file_name()
        .map_or_default(|name| name.to_string_lossy().into_owned());
    let file = tokio::fs::File::open(&path)
        .await
        .map_err(ErrorPayload::internal)?;
    Ok(remotes
        .client(&remote)?
        .upload(&UploadContent { server, name }, file, |_| {})
        .await?)
}
