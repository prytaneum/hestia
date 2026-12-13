use crate::download::{DownloadError, Job};

pub(in crate::download) fn check(
    job: &Job,
    len: u64,
    hash: Option<String>,
) -> Result<(), DownloadError> {
    if let Some(size) = job.size
        && size != len
    {
        return Err(DownloadError::Integrity {
            url: job.url.clone(),
            expected: format!("{size} bytes"),
            actual: format!("{len} bytes"),
        });
    }

    if let (Some(checksum), Some(actual)) = (&job.checksum, hash)
        && !checksum.matches(&actual)
    {
        return Err(DownloadError::Integrity {
            url: job.url.clone(),
            expected: checksum.expected().to_owned(),
            actual,
        });
    }

    Ok(())
}
