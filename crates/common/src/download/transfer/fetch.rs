use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use reqwest::{Client, Response};

use super::{executable::mark_executable, stream::stream};
use crate::download::{
    DownloadError, Job,
    integrity::check,
    report::{Event, Events},
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(60 * 60);

pub(super) async fn fetch(http: &Client, job: &Job, events: &Events) -> Result<u64, DownloadError> {
    let part = part_path(&job.dest);
    let mut written = 0;
    let result = download(http, job, &part, events, &mut written).await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&part).await;
        events.emit(Event::Rewind(written));
    }
    result.map(|()| written)
}

async fn download(
    http: &Client,
    job: &Job,
    part: &Path,
    events: &Events,
    written: &mut u64,
) -> Result<(), DownloadError> {
    if let Some(parent) = job.dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(DownloadError::io(parent))?;
    }

    let response = request(http, job).await?;
    let hash = stream(response, job, part, events, written).await?;
    check(job, *written, hash)?;

    if job.executable {
        mark_executable(part)
            .await
            .map_err(DownloadError::io(part))?;
    }

    let (from, to) = (part.to_path_buf(), job.dest.clone());
    tokio::task::spawn_blocking(move || crate::fs::rename(&from, &to))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(DownloadError::io(&job.dest))
}

async fn request(http: &Client, job: &Job) -> Result<Response, DownloadError> {
    let response = http
        .get(&job.url)
        .timeout(REQUEST_TIMEOUT)
        .send()
        .await
        .map_err(|source| DownloadError::Network {
            url: job.url.clone(),
            source,
        })?;

    let status = response.status();
    if !status.is_success() {
        return Err(DownloadError::Status {
            url: job.url.clone(),
            status: status.as_u16(),
        });
    }
    Ok(response)
}

fn part_path(dest: &Path) -> PathBuf {
    let mut name = dest.as_os_str().to_owned();
    name.push(format!(".{}.part", uuid::Uuid::new_v4()));
    PathBuf::from(name)
}
