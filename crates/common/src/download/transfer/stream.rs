use std::{path::Path, time::Duration};

use reqwest::Response;
use tokio::{
    fs::File,
    io::{AsyncWriteExt, BufWriter},
};

use crate::download::{
    DownloadError, Job,
    integrity::Hasher,
    report::{Event, Events},
};

const STALL_TIMEOUT: Duration = Duration::from_secs(30);

pub(super) async fn stream(
    mut response: Response,
    job: &Job,
    part: &Path,
    events: &Events,
    written: &mut u64,
) -> Result<Option<String>, DownloadError> {
    let mut hasher = job.checksum.as_ref().map(Hasher::new);
    let mut file = BufWriter::new(File::create(part).await.map_err(DownloadError::io(part))?);

    while let Some(chunk) = tokio::time::timeout(STALL_TIMEOUT, response.chunk())
        .await
        .map_err(|_| DownloadError::Stalled {
            url: job.url.clone(),
        })?
        .map_err(|source| DownloadError::Network {
            url: job.url.clone(),
            source,
        })?
    {
        file.write_all(&chunk)
            .await
            .map_err(DownloadError::io(part))?;
        if let Some(hasher) = &mut hasher {
            hasher.update(&chunk);
        }
        let len = chunk.len() as u64;
        *written += len;
        events.emit(Event::Bytes(len));
    }

    file.flush().await.map_err(DownloadError::io(part))?;
    Ok(hasher.map(Hasher::finish))
}
