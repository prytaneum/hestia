use common::error::ErrorPayload;
use minecraft::instance::{
    GameVersion, Instance, InstanceError, InstanceUpdate, Instances, LaunchOptions, LoaderKind,
    LoaderVersion, LogLine, NewInstance,
};
use minecraft::process::Usage;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use super::Processes;
use super::runs::{self, Operation};
use super::status::{InstanceStatus, StatusEvent};
use super::usage;
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all, err(level = "warn", Debug))]
pub async fn game_versions(instances: State<'_, Instances>) -> CommandResult<Vec<GameVersion>> {
    Ok(instances.game_versions().await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn loaders(instances: State<'_, Instances>) -> CommandResult<Vec<LoaderKind>> {
    Ok(instances.loaders())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), err(level = "warn", Debug))]
pub async fn loader_versions(
    instances: State<'_, Instances>,
    loader: LoaderKind,
    game: String,
) -> CommandResult<Vec<LoaderVersion>> {
    Ok(instances.loader_versions(loader, &game).await?)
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
    instance: NewInstance,
) -> CommandResult<Instance> {
    Ok(instances.create(instance).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances, update), fields(%id), err(level = "warn", Debug))]
pub async fn update_instance(
    instances: State<'_, Instances>,
    id: Uuid,
    update: InstanceUpdate,
) -> CommandResult<Instance> {
    Ok(instances.update(id, update).await?)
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
            None if detached => processes.set(&app, id, InstanceStatus::Exited { code: None }),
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
