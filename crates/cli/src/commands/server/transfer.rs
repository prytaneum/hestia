use std::path::Path;

use api::protocol::{Download, Envelope, Upload};
use client::{Client, ClientError};

use crate::app::App;
use crate::ui::usage_error;

pub async fn upload<U: Upload>(
    app: &App,
    client: &Client,
    path: &Path,
    route: impl FnOnce(String) -> U,
) -> Result<<U::Response as Envelope>::Payload, ClientError> {
    let failed = |source| ClientError::Io {
        target: path.display().to_string(),
        source,
    };
    let metadata = tokio::fs::metadata(path).await.map_err(failed)?;
    let Some(name) = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|_| metadata.is_file())
    else {
        usage_error(format_args!("{} is not a file", path.display()));
    };
    let file = tokio::fs::File::open(path).await.map_err(failed)?;
    let progress = app.output.progress();
    client
        .upload(&route(name.to_owned()), file, move |sent| {
            if sent < metadata.len() {
                progress.bytes("Uploading", sent, metadata.len());
            } else {
                progress.stage("Adding");
            }
        })
        .await
}

pub async fn download(
    app: &App,
    client: &Client,
    route: &impl Download,
    target: &Path,
) -> Result<(), ClientError> {
    if tokio::fs::try_exists(target).await.unwrap_or(false) {
        usage_error(format_args!("{} already exists", target.display()));
    }
    let progress = app.output.progress();
    progress.stage("Preparing");
    client
        .save(route, target, |received, total| {
            progress.bytes("Downloading", received, total);
        })
        .await?;
    drop(progress);
    app.output
        .note(format_args!("Saved to {}", target.display()));
    Ok(())
}
