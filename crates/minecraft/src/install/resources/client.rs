use std::io;
use std::path::{Path, PathBuf};

use common::download::{Checksum, Job};

use super::{Jobs, single};
use crate::game::{GameError, GamePaths, ResolvedVersion, Side, VersionInfo};

pub(in crate::install) fn job(
    paths: &GamePaths,
    resolved: &ResolvedVersion,
    jobs: &mut Jobs,
) -> Result<(), GameError> {
    let client = resolved
        .info
        .download(Side::Client)
        .ok_or_else(|| GameError::Internal(format!("{} has no client download", resolved.game)))?;
    single(&paths.versions, &resolved.game)?;
    let dest = paths.game_jar(&resolved.game, Side::Client);
    jobs.add(
        Job::new(client.url.clone(), dest)
            .size(client.size)
            .checksum(Checksum::Sha1(client.sha1.clone())),
    );
    Ok(())
}

pub(in crate::install) async fn link(
    paths: &GamePaths,
    resolved: &ResolvedVersion,
) -> Result<(), GameError> {
    if resolved.id == resolved.game {
        return Ok(());
    }
    let source = paths.game_jar(&resolved.game, Side::Client);
    let target = paths.version_file(&resolved.id, "jar");
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(GameError::io(parent))?;
    }
    match tokio::fs::remove_file(&target).await {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            return Err(GameError::io(&target)(error));
        }
        _ => {}
    }
    hard_link_or_copy(&source, &target)
        .await
        .map_err(GameError::io(&target))
}

async fn hard_link_or_copy(source: &Path, target: &Path) -> io::Result<()> {
    if let Err(error) = tokio::fs::hard_link(source, target).await {
        tracing::debug!(%error, "hard link failed, copying client jar");
        tokio::fs::copy(source, target).await?;
    }
    Ok(())
}

pub(in crate::install) fn log_config_job(
    paths: &GamePaths,
    info: &VersionInfo,
    jobs: &mut Jobs,
) -> Result<Option<PathBuf>, GameError> {
    let Some(config) = info.log_config() else {
        return Ok(None);
    };
    let dest = single(&paths.log_configs(), &config.file.id)?;
    jobs.add(
        Job::new(config.file.url.clone(), &dest)
            .size(config.file.size)
            .checksum(Checksum::Sha1(config.file.sha1.clone())),
    );
    Ok(Some(dest))
}
