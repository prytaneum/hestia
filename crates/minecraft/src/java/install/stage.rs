use std::path::{Path, PathBuf};

use common::download::{Downloader, Job, Progress};

use super::{InstallPlan, guard, links};
use crate::java::{JavaError, Vendor};

pub(super) async fn stage(
    dir: &Path,
    vendor: Vendor,
    plan: InstallPlan,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), JavaError> {
    let contained = |path: &str| {
        guard::contained(Path::new(path)).ok_or_else(|| JavaError::UnsafePath {
            vendor,
            path: path.to_owned(),
        })
    };

    for directory in &plan.directories {
        let path = dir.join(contained(directory)?);
        tokio::fs::create_dir_all(&path)
            .await
            .map_err(JavaError::io(&path))?;
    }

    let jobs = plan
        .files
        .into_iter()
        .map(|file| {
            Ok(Job::new(file.url, dir.join(contained(&file.path)?))
                .size(file.size)
                .checksum(file.checksum)
                .executable(file.executable))
        })
        .collect::<Result<Vec<_>, JavaError>>()?;
    tracing::debug!(files = jobs.len(), "downloading runtime files");
    downloader.run(jobs, on_progress).await?;

    for link in &plan.links {
        let path = contained(&link.path)?;
        let resolved = path
            .parent()
            .map(|parent| parent.join(&link.target))
            .and_then(|target| guard::contained(&target))
            .ok_or_else(|| JavaError::UnsafePath {
                vendor,
                path: format!("{} -> {}", link.path, link.target),
            })?;
        links::create(dir, &path, &link.target, &resolved)
            .await
            .map_err(JavaError::io(&dir.join(&path)))?;
    }
    tracing::debug!(links = plan.links.len(), "runtime staged");
    Ok(())
}

pub(super) fn staging_dir(staging: &Path, label: &str, id: &str) -> PathBuf {
    staging.join(format!("java-{label}-{id}-{}", uuid::Uuid::new_v4()))
}
