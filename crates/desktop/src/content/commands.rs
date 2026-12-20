use std::path::PathBuf;
use std::time::{Duration, Instant};

use common::download::Progress;
use common::error::ErrorPayload;
use common::pagination::Paginated;
use minecraft::content::{
    Category, Content, ContentFile, ContentKind, Folder, Imported, InstallReport, InstallRequest,
    KeyStatus, Planned, Project, ProjectDetails, ProviderId, ProviderInfo, SearchQuery, Target,
    Update, Version, World,
};
use minecraft::instance::{InstanceError, Instances};
use minecraft::loader::Loaders;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use super::events::{
    INSTALL_PLANNED_EVENT, INSTALL_PROGRESS_EVENT, InstallPlannedEvent, InstallProgressEvent,
};
use super::scope::{ensure, scope, supported};
use super::share::share;
use crate::command::CommandResult;
use crate::instance::Processes;

const EMIT_INTERVAL: Duration = Duration::from_millis(100);

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn providers(content: State<'_, Content>) -> CommandResult<Vec<ProviderInfo>> {
    Ok(content.providers().await)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(content), err(level = "warn", Debug))]
pub async fn search(
    content: State<'_, Content>,
    query: SearchQuery,
) -> CommandResult<Paginated<Project>> {
    Ok(content.search(&query).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(content), err(level = "warn", Debug))]
pub async fn categories(
    content: State<'_, Content>,
    provider: ProviderId,
    kind: ContentKind,
) -> CommandResult<Vec<Category>> {
    Ok(content.categories(&provider, kind).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(content), err(level = "warn", Debug))]
pub async fn project_details(
    content: State<'_, Content>,
    provider: ProviderId,
    project_id: String,
) -> CommandResult<ProjectDetails> {
    Ok(content.details(&provider, &project_id).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(content), err(level = "warn", Debug))]
pub async fn versions(
    content: State<'_, Content>,
    provider: ProviderId,
    project_id: String,
    kind: ContentKind,
    target: Target,
) -> CommandResult<Vec<Version>> {
    Ok(content
        .versions(&provider, &project_id, kind, &target)
        .await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances, loaders), fields(%instance_id), err(level = "warn", Debug))]
pub async fn content_kinds(
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    instance_id: Uuid,
) -> CommandResult<Vec<ContentKind>> {
    let (_, target) = scope(&instances, instance_id).await?;
    supported(&loaders, &target)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn list_content(
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
    folder: Folder,
) -> CommandResult<Vec<ContentFile>> {
    let (root, _) = scope(&instances, instance_id).await?;
    Ok(content.list(&root, &folder).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, content, instances, loaders), fields(%instance_id), err(level = "warn", Debug))]
pub async fn install_content(
    app: AppHandle,
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    instance_id: Uuid,
    folder: Folder,
    request: InstallRequest,
) -> CommandResult<InstallReport> {
    let (root, target) = scope(&instances, instance_id).await?;
    ensure(&loaders, &target, folder.kind)?;
    let on_plan = |items: &[Planned]| {
        let _ = app.emit(
            INSTALL_PLANNED_EVENT,
            InstallPlannedEvent {
                instance_id,
                project_id: &request.project_id,
                items,
            },
        );
    };
    let mut last_emit: Option<Instant> = None;
    let on_progress = |progress: Progress| {
        let finished = progress.done_files == progress.total_files;
        if finished || last_emit.is_none_or(|at| at.elapsed() >= EMIT_INTERVAL) {
            last_emit = Some(Instant::now());
            let _ = app.emit(
                INSTALL_PROGRESS_EVENT,
                InstallProgressEvent {
                    instance_id,
                    project_id: request.project_id.clone(),
                    done: progress.done_bytes,
                    total: progress.total_bytes,
                },
            );
        }
    };
    let report = content
        .install(&root, &folder, &target, &request, on_plan, on_progress)
        .await?;
    share(&app, instance_id, folder.kind);
    Ok(report)
}

#[tauri::command]
#[tracing::instrument(skip(app, content, instances, loaders), fields(%instance_id), err(level = "warn", Debug))]
pub async fn import_file(
    app: AppHandle,
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    instance_id: Uuid,
    path: PathBuf,
    world: Option<String>,
) -> CommandResult<Imported> {
    let (root, target) = scope(&instances, instance_id).await?;
    let inspection = content
        .inspect(&path, &loaders.mod_manifests(), world.as_deref())
        .await?;
    ensure(&loaders, &target, inspection.kind)?;
    let imported = content
        .import(&root, &path, &inspection, world.as_deref())
        .await?;
    share(&app, instance_id, inspection.kind);
    Ok(imported)
}

#[tauri::command]
#[tracing::instrument(skip(app, content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn toggle(
    app: AppHandle,
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
    folder: Folder,
    file_name: String,
    enabled: bool,
) -> CommandResult<String> {
    let (root, _) = scope(&instances, instance_id).await?;
    let name = content.toggle(&root, &folder, &file_name, enabled).await?;
    share(&app, instance_id, folder.kind);
    Ok(name)
}

#[tauri::command]
#[tracing::instrument(skip(app, content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn remove_file(
    app: AppHandle,
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
    folder: Folder,
    file_name: String,
) -> CommandResult<()> {
    let (root, _) = scope(&instances, instance_id).await?;
    content.remove(&root, &folder, &file_name).await?;
    share(&app, instance_id, folder.kind);
    Ok(())
}

#[tauri::command]
#[tracing::instrument(skip(content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn content_updates(
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
    folder: Folder,
) -> CommandResult<Vec<Update>> {
    let (root, target) = scope(&instances, instance_id).await?;
    Ok(content.updates(&root, &folder, &target).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn worlds(
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
) -> CommandResult<Vec<World>> {
    let (root, _) = scope(&instances, instance_id).await?;
    Ok(content.worlds(&root).await?)
}

#[tauri::command]
#[tracing::instrument(skip(content, instances, processes), fields(%instance_id), err(level = "warn", Debug))]
pub async fn remove_world(
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    instance_id: Uuid,
    world: String,
) -> CommandResult<()> {
    if processes.is_active(instance_id) {
        return Err(InstanceError::Running(instance_id).into());
    }
    let (root, _) = scope(&instances, instance_id).await?;
    Ok(content.remove_world(&root, &world).await?)
}

#[tauri::command]
#[tracing::instrument(skip(content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn backup_world(
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
    world: String,
) -> CommandResult<String> {
    let (root, _) = scope(&instances, instance_id).await?;
    Ok(content.backup_world(&root, &world).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, content, instances), fields(%instance_id), err(level = "warn", Debug))]
pub async fn open_content_folder(
    app: AppHandle,
    content: State<'_, Content>,
    instances: State<'_, Instances>,
    instance_id: Uuid,
    folder: Folder,
) -> CommandResult<()> {
    let (root, _) = scope(&instances, instance_id).await?;
    let dir = content.path(&root, &folder).await?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(ErrorPayload::internal)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn curseforge_key(content: State<'_, Content>) -> CommandResult<KeyStatus> {
    Ok(content.curseforge_key().await?)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn set_curseforge_key(
    content: State<'_, Content>,
    key: Option<String>,
) -> CommandResult<()> {
    Ok(content.set_curseforge_key(key.as_deref()).await?)
}
