use common::error::ErrorPayload;
use minecraft::instance::{Instances, Screenshot};
use tauri::image::Image;
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

use crate::command::CommandResult;

#[tauri::command]
#[tracing::instrument(level = "debug", skip(instances), err(level = "warn", Debug))]
pub async fn screenshots(
    instances: State<'_, Instances>,
    id: Option<Uuid>,
) -> CommandResult<Vec<Screenshot>> {
    Ok(instances.screenshots(id).await?)
}

#[tauri::command]
#[tracing::instrument(skip(instances), fields(%id), err(level = "warn", Debug))]
pub async fn remove_screenshot(
    instances: State<'_, Instances>,
    id: Uuid,
    file_name: String,
) -> CommandResult<()> {
    Ok(instances.remove_screenshot(id, &file_name).await?)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(app, instances), fields(%id), err(level = "warn", Debug))]
pub async fn copy_screenshot(
    app: AppHandle,
    instances: State<'_, Instances>,
    id: Uuid,
    file_name: String,
) -> CommandResult<()> {
    let pixels = instances.screenshot_pixels(id, &file_name).await?;
    app.clipboard()
        .write_image(&Image::new_owned(pixels.rgba, pixels.width, pixels.height))
        .map_err(ErrorPayload::internal)
}

#[tauri::command]
#[tracing::instrument(level = "debug", skip(app, instances), fields(%id), err(level = "warn", Debug))]
pub async fn reveal_screenshot(
    app: AppHandle,
    instances: State<'_, Instances>,
    id: Uuid,
    file_name: String,
) -> CommandResult<()> {
    let path = instances.screenshot_path(id, &file_name).await?;
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(ErrorPayload::internal)
}
