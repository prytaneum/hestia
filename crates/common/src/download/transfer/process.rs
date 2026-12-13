use std::time::Duration;

use reqwest::Client;

use super::{executable::mark_executable, fetch::fetch};
use crate::download::{
    DownloadError, Job,
    integrity::existing,
    report::{Event, Events},
};

const ATTEMPTS: u32 = 3;
const RETRY_DELAY: Duration = Duration::from_millis(500);

pub(in crate::download) async fn process(
    http: &Client,
    job: &Job,
    events: &Events,
) -> Result<(), DownloadError> {
    if let Some(len) = existing(job).await? {
        if job.executable {
            mark_executable(&job.dest)
                .await
                .map_err(DownloadError::io(&job.dest))?;
        }
        events.emit(Event::Bytes(len));
        complete(job, len, events);
        return Ok(());
    }

    let mut attempt = 1;
    loop {
        match fetch(http, job, events).await {
            Ok(written) => {
                complete(job, written, events);
                return Ok(());
            }
            Err(error) if error.is_retryable() && attempt < ATTEMPTS => {
                tracing::warn!(url = %job.url, attempt, max = ATTEMPTS, %error, "download failed, retrying");
                tokio::time::sleep(RETRY_DELAY * attempt).await;
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

fn complete(job: &Job, len: u64, events: &Events) {
    if job.size.is_none() {
        events.emit(Event::Total(len));
    }
    events.emit(Event::File);
}
