use std::io;
use std::path::Path;

use common::download::{Checksum, Job};

use super::jobs::{Jobs, single};
use crate::instance::loader::ResolvedVersion;
use crate::instance::{InstanceError, InstancePaths};

pub(super) fn job(
    paths: &InstancePaths,
    resolved: &ResolvedVersion,
    jobs: &mut Jobs,
) -> Result<(), InstanceError> {
    let client = resolved.info.client().ok_or_else(|| {
        InstanceError::Internal(format!("{} has no client download", resolved.game))
    })?;
    let dir = single(&paths.versions, &resolved.game)?;
    let dest = dir.join(format!("{}.jar", resolved.game));
    jobs.add(
        Job::new(client.url.clone(), dest)
            .size(client.size)
            .checksum(Checksum::Sha1(client.sha1.clone())),
    );
    Ok(())
}

pub(super) async fn link(
    paths: &InstancePaths,
    resolved: &ResolvedVersion,
) -> Result<(), InstanceError> {
    if resolved.id == resolved.game {
        return Ok(());
    }
    let source = paths.version_file(&resolved.game, "jar");
    let target = paths.version_file(&resolved.id, "jar");
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(InstanceError::io(parent))?;
    }
    match tokio::fs::remove_file(&target).await {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(InstanceError::io(&target)(error));
        }
        _ => {}
    }
    hard_link_or_copy(&source, &target)
        .await
        .map_err(InstanceError::io(&target))
}

async fn hard_link_or_copy(source: &Path, target: &Path) -> io::Result<()> {
    if let Err(error) = tokio::fs::hard_link(source, target).await {
        tracing::debug!(%error, "hard link failed, copying client jar");
        tokio::fs::copy(source, target).await?;
    }
    Ok(())
}
