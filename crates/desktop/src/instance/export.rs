use std::path::PathBuf;

use common::error::ErrorPayload;
use minecraft::instance::{ExportFormat, ExportRequest, ExportTree, Instances};
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use super::runs::{self, Operation};
use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip_all)]
pub async fn export_formats(instances: State<'_, Instances>) -> CommandResult<Vec<ExportFormat>> {
    Ok(instances.export_formats())
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), fields(%id), err(level = "warn", Debug))]
pub async fn export_tree(instances: State<'_, Instances>, id: Uuid) -> CommandResult<ExportTree> {
    Ok(instances.export_tree(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(app, instances, request), fields(%id), err(level = "warn", Debug))]
pub async fn export_instance(
    app: AppHandle,
    instances: State<'_, Instances>,
    id: Uuid,
    request: ExportRequest,
) -> CommandResult<()> {
    instances.check_export(&request)?;
    Ok(runs::start(&app, id, Operation::Export(Box::new(request))).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(app), err(level = "warn", Debug))]
pub async fn reveal_export(app: AppHandle, path: PathBuf) -> CommandResult<()> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(ErrorPayload::internal)
}
