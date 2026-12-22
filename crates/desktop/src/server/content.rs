use std::path::PathBuf;

use api::content::{
    ContentFile, ContentKind, ContentRequest, ContentToggle, ContentUpdate, GetCurseForgeKey,
    ImportedContent, InstallContent, InstallReport, KeyStatus, ListContent, ListContentUpdates,
    RemoveContent, ToggleContent, ToggledContent, UploadContent,
};
use common::error::ErrorPayload;
use tauri::State;

use crate::command::CommandResult;
use crate::daemon::Remotes;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn server_content(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    kind: ContentKind,
) -> CommandResult<Vec<ContentFile>> {
    let route = ListContent {
        server,
        kind: Some(kind),
    };
    Ok(remotes.send(&remote, &route, &()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn server_content_updates(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    kind: ContentKind,
) -> CommandResult<Vec<ContentUpdate>> {
    let route = ListContentUpdates {
        server,
        kind: Some(kind),
    };
    Ok(remotes.send(&remote, &route, &()).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(remotes), err(level = "warn", Debug))]
pub async fn server_curseforge_key(
    remotes: State<'_, Remotes>,
    remote: String,
) -> CommandResult<KeyStatus> {
    Ok(remotes.send(&remote, &GetCurseForgeKey {}, &()).await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn install_server_content(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    request: ContentRequest,
) -> CommandResult<InstallReport> {
    Ok(remotes
        .send(&remote, &InstallContent { server }, &request)
        .await?)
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

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn toggle_server_content(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    file: String,
    enabled: bool,
) -> CommandResult<ToggledContent> {
    Ok(remotes
        .send(
            &remote,
            &ToggleContent { server, file },
            &ContentToggle { enabled },
        )
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(remotes), err(level = "warn", Debug))]
pub async fn remove_server_content(
    remotes: State<'_, Remotes>,
    remote: String,
    server: String,
    file: String,
) -> CommandResult<()> {
    Ok(remotes
        .send(&remote, &RemoveContent { server, file }, &())
        .await?)
}
