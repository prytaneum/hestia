use std::path::Path;

use super::jobs::Jobs;
use crate::instance::InstancePaths;
use crate::instance::loader::ResolvedVersion;

pub(super) async fn complete(
    paths: &InstancePaths,
    resolved: &ResolvedVersion,
    jobs: &Jobs,
    virtual_dir: Option<&Path>,
) -> bool {
    let required = [
        paths.version_file(&resolved.id, "jar"),
        paths.natives_dir(&resolved.id),
    ];
    for path in required
        .iter()
        .map(std::path::PathBuf::as_path)
        .chain(virtual_dir)
        .chain(jobs.dests())
    {
        if !tokio::fs::try_exists(path).await.unwrap_or(false) {
            tracing::info!(path = %path.display(), "installed file missing");
            return false;
        }
    }
    true
}
