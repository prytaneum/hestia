use std::io::ErrorKind;

use tokio::{fs::File, io::AsyncReadExt};

use super::{Hasher, check};
use crate::download::{DownloadError, Job};

const BUFFER: usize = 64 * 1024;

pub(in crate::download) async fn existing(job: &Job) -> Result<Option<u64>, DownloadError> {
    if job.size.is_none() && job.checksum.is_none() {
        return Ok(None);
    }

    let mut file = match File::open(&job.dest).await {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(DownloadError::io(&job.dest)(error)),
    };

    let len = file
        .metadata()
        .await
        .map_err(DownloadError::io(&job.dest))?
        .len();
    if job.size.is_some_and(|size| size != len) {
        return Ok(None);
    }

    let hash = match &job.checksum {
        Some(checksum) => Some(hash(&mut file, Hasher::new(checksum), job).await?),
        None => None,
    };

    Ok(check(job, len, hash).is_ok().then_some(len))
}

async fn hash(file: &mut File, mut hasher: Hasher, job: &Job) -> Result<String, DownloadError> {
    let mut buffer = vec![0; BUFFER];
    loop {
        let read = file
            .read(&mut buffer)
            .await
            .map_err(DownloadError::io(&job.dest))?;
        if read == 0 {
            return Ok(hasher.finish());
        }
        hasher.update(&buffer[..read]);
    }
}
