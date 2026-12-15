use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::resources::Jobs;
use crate::core::fs;
use crate::core::host::Arch;
use crate::game::{GameError, GamePaths, ResolvedVersion};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(in crate::install) struct InstallMarker {
    pub revision: String,
    pub java_arch: Arch,
}

impl InstallMarker {
    pub(in crate::install) async fn read(path: &Path) -> Option<Self> {
        fs::read_json(path).await
    }

    pub(in crate::install) async fn write(&self, path: &Path) -> Result<(), GameError> {
        fs::write_json(path, self)
            .await
            .map_err(GameError::io(path))
    }
}

pub(in crate::install) async fn complete(
    paths: &GamePaths,
    resolved: &ResolvedVersion,
    jobs: &Jobs,
    extra: &[PathBuf],
) -> bool {
    let required = [
        paths.version_file(&resolved.id, "jar"),
        paths.natives_dir(&resolved.id),
    ];
    for path in required
        .iter()
        .chain(extra)
        .map(PathBuf::as_path)
        .chain(jobs.dests())
    {
        if !tokio::fs::try_exists(path).await.unwrap_or(false) {
            tracing::info!(path = %path.display(), "installed file missing");
            return false;
        }
    }
    true
}
