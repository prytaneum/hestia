use std::path::PathBuf;

use minecraft::instance::{Candidate, ImportSource, Instance, Instances, RunsOn};
use minecraft::loader::Loaders;
use tauri::{AppHandle, State};

use super::runs::{self, Operation};
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn import_sources(instances: State<'_, Instances>) -> CommandResult<Vec<ImportSource>> {
    Ok(instances.import_sources())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances, loaders), err(level = "warn", Debug))]
pub async fn import_candidates(
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    source: String,
    root: PathBuf,
) -> CommandResult<Vec<Candidate>> {
    Ok(instances
        .import_candidates(&loaders, &source, &root)
        .await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, instances, loaders), err(level = "warn", Debug))]
pub async fn import_instance(
    app: AppHandle,
    instances: State<'_, Instances>,
    loaders: State<'_, Loaders>,
    source: String,
    root: PathBuf,
    folder: String,
    runs_on: Option<RunsOn>,
) -> CommandResult<Instance> {
    let (instance, candidate) = instances
        .create_from_import(&loaders, &source, &root, &folder, runs_on)
        .await?;
    start(&app, instance, candidate).await
}

pub async fn start(
    app: &AppHandle,
    instance: Instance,
    candidate: Candidate,
) -> CommandResult<Instance> {
    runs::start(app, instance.id, Operation::Import(Box::new(candidate))).await?;
    Ok(instance)
}
