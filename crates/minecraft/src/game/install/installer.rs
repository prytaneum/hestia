use std::path::{Path, PathBuf};

use common::download::Downloader;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::jobs::{Jobs, single};
use super::libraries::{self, NativeJar};
use super::{InstallProgress, InstallTarget, assets, client, processor};
use crate::core::fs::{self, Locks};
use crate::core::host::Arch;
use crate::game::{AssetIndex, Environment, Features, GameError, GamePaths, ResolvedVersion};

const INSTALL_REVISION: &str = "1";

pub(crate) struct InstalledVersion {
    pub index_id: String,
    pub index: AssetIndex,
    pub log_config: Option<PathBuf>,
}

struct Planned {
    jobs: Jobs,
    natives: Vec<NativeJar>,
    log_config: Option<PathBuf>,
}

pub(crate) struct Installer {
    paths: GamePaths,
    downloader: Downloader,
    locks: Locks<String>,
}

impl Installer {
    pub(crate) fn new(paths: GamePaths, downloader: Downloader) -> Self {
        Self {
            paths,
            downloader,
            locks: Locks::default(),
        }
    }

    #[tracing::instrument(skip_all, fields(id = %resolved.id, java_arch = ?target.runtime.arch, force))]
    pub(crate) async fn install(
        &self,
        resolved: &ResolvedVersion,
        target: &InstallTarget<'_>,
        force: bool,
        mut on_progress: impl FnMut(InstallProgress),
    ) -> Result<InstalledVersion, GameError> {
        let _guard = self.locks.acquire(&resolved.id).await;
        let environment = Environment {
            os: target.os,
            arch: target.runtime.arch,
            features: Features::default(),
        };
        let marker = InstallMarker {
            revision: revision(resolved)?,
            java_arch: target.runtime.arch,
        };
        let marker_path = self.paths.installed_marker(&resolved.id);
        let index_ref = assets::index_ref(&resolved.info)?;
        let index_path = assets::index_path(&self.paths, index_ref)?;

        if !force
            && InstallMarker::read(&marker_path).await.as_ref() == Some(&marker)
            && let Some(index) = assets::read_index(&index_path).await
        {
            let planned = self.plan(resolved, &environment, &index)?;
            let virtual_dir = self.virtual_dir(&index_ref.id, &index)?;
            let extra: Vec<PathBuf> = virtual_dir
                .into_iter()
                .chain(processor::artifacts(&self.paths, resolved)?)
                .collect();
            if complete(&self.paths, resolved, &planned.jobs, &extra).await {
                tracing::debug!("version already installed");
                return Ok(InstalledVersion {
                    index_id: index_ref.id.clone(),
                    index,
                    log_config: planned.log_config,
                });
            }
        }

        tracing::info!("installing version files");
        let index = assets::fetch_index(&self.paths, index_ref, &self.downloader).await?;
        let planned = self.plan(resolved, &environment, &index)?;
        tracing::debug!(files = planned.jobs.len(), "downloading version files");
        self.downloader
            .run(planned.jobs.into_vec(), |progress| {
                on_progress(InstallProgress::Download(progress));
            })
            .await?;
        libraries::extract(&self.paths, &resolved.id, planned.natives).await?;
        if index.is_virtual {
            assets::copy_virtual(&self.paths, &index_ref.id, &index).await?;
        }
        client::link(&self.paths, resolved).await?;
        processor::run(&self.paths, resolved, target, &mut on_progress).await?;
        marker.write(&marker_path).await?;
        tracing::info!("version installed");
        Ok(InstalledVersion {
            index_id: index_ref.id.clone(),
            index,
            log_config: planned.log_config,
        })
    }

    fn plan(
        &self,
        resolved: &ResolvedVersion,
        environment: &Environment,
        index: &AssetIndex,
    ) -> Result<Planned, GameError> {
        let mut jobs = Jobs::default();
        client::job(&self.paths, resolved, &mut jobs)?;
        let natives = libraries::jobs(
            &resolved.info.libraries,
            &self.paths.libraries,
            environment,
            &mut jobs,
        )?;
        assets::object_jobs(&self.paths, index, &mut jobs)?;
        let log_config = client::log_config_job(&self.paths, &resolved.info, &mut jobs)?;
        Ok(Planned {
            jobs,
            natives,
            log_config,
        })
    }

    fn virtual_dir(&self, id: &str, index: &AssetIndex) -> Result<Option<PathBuf>, GameError> {
        if index.is_virtual {
            single(&self.paths.virtual_assets(), id).map(Some)
        } else {
            Ok(None)
        }
    }
}

fn revision(resolved: &ResolvedVersion) -> Result<String, GameError> {
    let bytes = serde_json::to_vec(&resolved.info)
        .map_err(|error| GameError::Internal(error.to_string()))?;
    let digest = Sha256::digest(bytes);
    let hash: String = digest[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(format!("{INSTALL_REVISION}-{hash}"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct InstallMarker {
    pub revision: String,
    pub java_arch: Arch,
}

impl InstallMarker {
    pub(super) async fn read(path: &Path) -> Option<Self> {
        fs::read_json(path).await
    }

    pub(super) async fn write(&self, path: &Path) -> Result<(), GameError> {
        fs::write_json(path, self)
            .await
            .map_err(GameError::io(path))
    }
}

pub(super) async fn complete(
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
