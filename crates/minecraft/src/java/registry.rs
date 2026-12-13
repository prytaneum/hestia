use std::io::ErrorKind;
use std::path::Path;

use super::install::Marker;
use super::{JavaError, Runtime};

pub(crate) async fn managed(root: &Path) -> Result<Vec<Runtime>, JavaError> {
    let mut entries = match tokio::fs::read_dir(root).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(JavaError::io(root)(error)),
    };

    let mut runtimes = Vec::new();
    while let Some(entry) = entries.next_entry().await.map_err(JavaError::io(root))? {
        let dir = entry.path();
        let Some(marker) = Marker::read(&dir).await else {
            continue;
        };
        if entry.file_name().to_str() != Some(marker.id.as_str()) {
            tracing::warn!(dir = %dir.display(), id = %marker.id, "runtime marker does not match its directory");
            continue;
        }
        runtimes.push(marker.runtime(&dir));
    }
    runtimes.sort_by(|a, b| {
        b.major
            .cmp(&a.major)
            .then_with(|| a.id.as_str().cmp(b.id.as_str()))
    });
    tracing::debug!(count = runtimes.len(), "managed runtimes scanned");
    Ok(runtimes)
}
