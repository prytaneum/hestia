use std::path::PathBuf;

use common::download::{Downloader, Progress};
use sha2::{Digest, Sha256};

use super::marker::{InstallMarker, complete};
use super::processors;
use super::resources::{Jobs, NativeJar, assets, client, libraries, natives, single};
use crate::core::fs::Locks;
use crate::core::host::Os;
use crate::game::{
    AssetIndex, Environment, Features, GameError, GamePaths, InstalledVersion, ResolvedVersion,
    Side,
};
use crate::java::Runtime;
use crate::process::Runner;

#[derive(Debug, Clone, Copy)]
pub(crate) enum InstallProgress {
    Download(Progress),
    Process { done: u64, total: u64 },
}

pub(crate) struct InstallTarget<'a> {
    pub side: Side,
    pub os: Os,
    pub runtime: &'a Runtime,
    pub runner: &'a dyn Runner,
}

const INSTALL_REVISION: &str = "1";

struct Planned {
    jobs: Jobs,
    natives: Vec<NativeJar>,
    log_config: Option<PathBuf>,
}

pub struct Installer {
    paths: GamePaths,
    downloader: Downloader,
    locks: Locks<String>,
    processor_locks: Locks<String>,
}

impl Installer {
    pub fn new(paths: GamePaths, downloader: Downloader) -> Self {
        Self {
            paths,
            downloader,
            locks: Locks::default(),
            processor_locks: Locks::default(),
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
                .chain(processors::artifacts(&self.paths, resolved, target.side)?)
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
        natives::extract(&self.paths, &resolved.id, planned.natives).await?;
        if index.is_virtual {
            assets::copy_virtual(&self.paths, &index_ref.id, &index).await?;
        }
        client::link(&self.paths, resolved).await?;
        {
            let _processors = self.processor_locks.acquire(&resolved.game).await;
            processors::run(&self.paths, resolved, target, &mut on_progress).await?;
        }
        marker.write(&marker_path).await?;
        tracing::info!("version installed");
        Ok(InstalledVersion {
            index_id: index_ref.id.clone(),
            index,
            log_config: planned.log_config,
        })
    }

    pub(crate) fn paths(&self) -> &GamePaths {
        &self.paths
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
