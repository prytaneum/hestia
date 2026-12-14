use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::java::download::Marker;
use crate::java::{JavaError, Runtime};

pub(crate) struct Installed {
    pub dir: PathBuf,
    pub marker: Marker,
}

impl Installed {
    pub(crate) fn runtime(&self) -> Runtime {
        self.marker.runtime(&self.dir)
    }
}

pub(crate) async fn installed(root: &Path) -> Result<Vec<Installed>, JavaError> {
    let mut entries = match tokio::fs::read_dir(root).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(JavaError::io(root)(error)),
    };

    let mut installed = Vec::new();
    while let Some(entry) = entries.next_entry().await.map_err(JavaError::io(root))? {
        let dir = entry.path();
        let Some(marker) = Marker::read(&dir).await else {
            continue;
        };
        if entry.file_name().to_str() != Some(marker.id.as_str()) {
            tracing::warn!(dir = %dir.display(), id = %marker.id, "runtime marker does not match its directory");
            continue;
        }
        installed.push(Installed { dir, marker });
    }
    installed.sort_by(|a, b| {
        b.marker
            .major
            .cmp(&a.marker.major)
            .then_with(|| a.marker.id.as_str().cmp(b.marker.id.as_str()))
    });
    tracing::debug!(count = installed.len(), "managed runtimes scanned");
    Ok(installed)
}
