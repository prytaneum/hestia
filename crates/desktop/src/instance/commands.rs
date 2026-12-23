use std::path::PathBuf;

use common::error::ErrorPayload;
use minecraft::content::{Content, InstallRequest, Version};
use minecraft::instance::{
    IconChoice, Instance, InstanceError, InstanceUpdate, Instances, LaunchOptions, Modpack,
    NewInstance, PackOrigin, QuickPlaySupport, RecentPlay,
};
use minecraft::loader::{GameVersion, LoaderInfo, LoaderKind, LoaderVersion, Loaders};
use minecraft::process::{LogLine, Usage};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use super::runs::{self, Operation};
use super::status::{InstanceStatus, StatusEvent};
use super::usage;
use super::{Processes, import};
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn game_versions(
    loaders: State<'_, Loaders>,
    loader: LoaderKind,
) -> CommandResult<Vec<GameVersion>> {
    Ok(loaders.game_versions(loader).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn loaders(loaders: State<'_, Loaders>) -> CommandResult<Vec<LoaderInfo>> {
    Ok(loaders.info())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(loaders), err(level = "warn", Debug))]
pub async fn loader_versions(
    loaders: State<'_, Loaders>,
    loader: LoaderKind,
    game: String,
) -> CommandResult<Vec<LoaderVersion>> {
    Ok(loaders.versions(loader, &game).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn list(instances: State<'_, Instances>) -> CommandResult<Vec<Instance>> {
    Ok(instances.list().await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), fields(%id), err(level = "warn", Debug))]
pub async fn get(instances: State<'_, Instances>, id: Uuid) -> CommandResult<Instance> {
    Ok(instances.get(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip_all, err(level = "warn", Debug))]
pub async fn create(
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    instance: NewInstance,
) -> CommandResult<Instance> {
    Ok(instances.create(&loaders, instance).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, loaders, update), fields(%id), err(level = "warn", Debug))]
pub async fn update_instance(
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    id: Uuid,
    update: InstanceUpdate,
) -> CommandResult<Instance> {
    Ok(instances.update(&loaders, id, update).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, icon), fields(%id), err(level = "warn", Debug))]
pub async fn set_icon(
    instances: State<'_, Instances>,
    id: Uuid,
    icon: Option<IconChoice>,
) -> CommandResult<Instance> {
    Ok(instances.set_icon(id, icon).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), err(level = "warn", Debug))]
pub async fn read_icon(instances: State<'_, Instances>, path: PathBuf) -> CommandResult<String> {
    Ok(instances.read_icon(&path).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), fields(%id), err(level = "warn", Debug))]
pub async fn icon_image(
    instances: State<'_, Instances>,
    id: Uuid,
) -> CommandResult<Option<String>> {
    Ok(instances.icon_image(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, processes), fields(%id), err(level = "warn", Debug))]
pub async fn remove(
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    id: Uuid,
) -> CommandResult<()> {
    if processes.is_active(id) {
        return Err(InstanceError::Running(id).into());
    }
    Ok(instances.remove(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, instances, processes), fields(%id), err(level = "warn", Debug))]
pub async fn duplicate(
    app: AppHandle,
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    id: Uuid,
    name: String,
) -> CommandResult<Instance> {
    processes.hold(id)?;
    let begun = async {
        if instances.running(id).await.is_some() {
            return Err(InstanceError::Running(id));
        }
        let copy = instances.duplicate(id, &name).await?;
        runs::start(&app, copy.id, Operation::Duplicate(id)).await?;
        Ok(copy)
    }
    .await;
    if begun.is_err() {
        processes.release(id);
    }
    Ok(begun?)
}

#[tauri::command]
#[tracing::instrument(skip(app), fields(%id), err(level = "warn", Debug))]
pub async fn install_instance(app: AppHandle, id: Uuid) -> CommandResult<()> {
    Ok(runs::start(&app, id, Operation::Install).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app), fields(%id), err(level = "warn", Debug))]
pub async fn repair(app: AppHandle, id: Uuid) -> CommandResult<()> {
    Ok(runs::start(&app, id, Operation::Repair).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app), fields(%id), err(level = "warn", Debug))]
pub async fn launch(app: AppHandle, id: Uuid, options: Option<LaunchOptions>) -> CommandResult<()> {
    Ok(runs::start(&app, id, Operation::Launch(options.unwrap_or_default())).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances, loaders), fields(%id), err(level = "warn", Debug))]
pub async fn quick_play_support(
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    id: Uuid,
) -> CommandResult<QuickPlaySupport> {
    let instance = instances.get(id).await?;
    Ok(loaders.quick_play(&instance.game_version).await?)
}

#[tauri::command]
#[tracing::instrument(
    level = "debug",
    skip(instances, loaders, content),
    err(level = "warn", Debug)
)]
pub async fn recent_plays(
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    content: State<'_, Content>,
    id: Option<Uuid>,
    limit: usize,
    per_instance: bool,
) -> CommandResult<Vec<RecentPlay>> {
    Ok(instances
        .recent(&content, &loaders, id, limit, per_instance)
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, instances, processes), fields(%id), err(level = "warn", Debug))]
pub async fn stop(
    app: AppHandle,
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    id: Uuid,
) -> CommandResult<()> {
    if let Some(stop) = processes.take_stop(id) {
        let _ = stop.send(());
        return Ok(());
    }
    if instances.kill(id).await {
        processes.set(&app, id, InstanceStatus::Exited { code: None });
    }
    Ok(())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn status(
    app: AppHandle,
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
) -> CommandResult<Vec<StatusEvent>> {
    for instance in instances.list().await? {
        let id = instance.id;
        let detached = processes.is_detached(id);
        if processes.is_active(id) && !detached {
            continue;
        }
        match instances.running(id).await {
            Some(marker) => {
                if processes.detached(&app, id, &marker) {
                    usage::track(&app, id, marker.pid);
                }
            }
            None if detached => {
                instances.sync(id, None).await;
                processes.set(&app, id, InstanceStatus::Exited { code: None });
            }
            None => {}
        }
    }
    Ok(processes.statuses())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(app, processes), fields(%id))]
pub async fn dismiss(
    app: AppHandle,
    processes: State<'_, Processes>,
    id: Uuid,
) -> CommandResult<()> {
    processes.dismiss(&app, id);
    Ok(())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(processes), fields(%id))]
pub async fn logs(processes: State<'_, Processes>, id: Uuid) -> CommandResult<Vec<LogLine>> {
    Ok(processes.logs(id))
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(processes), fields(%id))]
pub async fn usage(processes: State<'_, Processes>, id: Uuid) -> CommandResult<Vec<Usage>> {
    Ok(processes.usage(id))
}

#[tauri::command]
#[tracing::instrument(skip(app, instances), fields(%id), err(level = "warn", Debug))]
pub async fn open_folder(
    app: AppHandle,
    instances: State<'_, Instances>,
    id: Uuid,
) -> CommandResult<()> {
    instances.get(id).await?;
    let dir = instances.dir(id);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(ErrorPayload::internal)?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(ErrorPayload::internal)
}

#[tauri::command]
#[tracing::instrument(skip(app, instances, loaders, content), err(level = "warn", Debug))]
pub async fn install_pack(
    app: AppHandle,
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    content: State<'_, Content>,
    request: InstallRequest,
) -> CommandResult<Instance> {
    start_pack(
        &app,
        &instances,
        &loaders,
        &content,
        PackOrigin::Remote(request),
    )
    .await
}

#[tauri::command]
#[tracing::instrument(skip(app, instances, loaders, content), err(level = "warn", Debug))]
pub async fn import_pack(
    app: AppHandle,
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    content: State<'_, Content>,
    path: PathBuf,
) -> CommandResult<Instance> {
    if let Some((instance, candidate)) = instances.create_from_archive(&loaders, &path).await? {
        return import::start(&app, instance, candidate).await;
    }
    start_pack(
        &app,
        &instances,
        &loaders,
        &content,
        PackOrigin::Local(path),
    )
    .await
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), fields(%id), err(level = "warn", Debug))]
pub async fn pack(instances: State<'_, Instances>, id: Uuid) -> CommandResult<Option<Modpack>> {
    Ok(instances.pack(id).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances, content), fields(%id), err(level = "warn", Debug))]
pub async fn pack_update(
    instances: State<'_, Instances>,
    content: State<'_, Content>,
    id: Uuid,
) -> CommandResult<Option<Version>> {
    Ok(instances.pack_update(id, &content).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, instances), fields(%id), err(level = "warn", Debug))]
pub async fn update_pack(
    app: AppHandle,
    instances: State<'_, Instances>,
    id: Uuid,
    version_id: String,
) -> CommandResult<()> {
    let Some(Modpack {
        provider: Some(provider),
        project_id: Some(project_id),
        ..
    }) = instances.pack(id).await?
    else {
        return Err(InstanceError::NotFound(id).into());
    };
    let request = InstallRequest {
        provider,
        project_id,
        version_id: Some(version_id),
    };
    Ok(runs::start(&app, id, Operation::Pack(PackOrigin::Remote(request))).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, processes), fields(%id), err(level = "warn", Debug))]
pub async fn unlink_pack(
    instances: State<'_, Instances>,
    processes: State<'_, Processes>,
    id: Uuid,
) -> CommandResult<()> {
    if processes.is_active(id) {
        return Err(InstanceError::Running(id).into());
    }
    Ok(instances.unlink_pack(id).await?)
}

async fn start_pack(
    app: &AppHandle,
    instances: &Instances,
    loaders: &Loaders,
    content: &Content,
    origin: PackOrigin,
) -> CommandResult<Instance> {
    let instance = instances
        .create_from_pack(loaders, content, &origin)
        .await?;
    runs::start(app, instance.id, Operation::Pack(origin)).await?;
    Ok(instance)
}
