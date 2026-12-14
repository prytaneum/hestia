use std::path::Path;

use common::download::{Downloader, Job, Progress};

use super::{FileTree, links};
use crate::fs;
use crate::java::{JavaError, Vendor};

pub(super) async fn stage(
    dir: &Path,
    vendor: Vendor,
    tree: FileTree,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), JavaError> {
    let contained = |path: &str| {
        fs::contained(Path::new(path)).ok_or_else(|| JavaError::UnsafePath {
            vendor,
            path: path.to_owned(),
        })
    };

    for directory in &tree.directories {
        let path = dir.join(contained(directory)?);
        tokio::fs::create_dir_all(&path)
            .await
            .map_err(JavaError::io(&path))?;
    }

    let jobs = tree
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

    for link in &tree.links {
        let path = contained(&link.path)?;
        let resolved = path
            .parent()
            .map(|parent| parent.join(&link.target))
            .and_then(|target| fs::contained(&target))
            .ok_or_else(|| JavaError::UnsafePath {
                vendor,
                path: format!("{} -> {}", link.path, link.target),
            })?;
        links::create(dir, &path, &link.target, &resolved)
            .await
            .map_err(JavaError::io(&dir.join(&path)))?;
    }
    tracing::debug!(links = tree.links.len(), "runtime files staged");
    Ok(())
}
