use std::path::PathBuf;

use common::download::{Downloader, Progress};
use sha2::{Digest, Sha256};

use super::assets;
use super::check;
use super::client;
use super::jobs::{Jobs, single};
use super::legacy_assets;
use super::libraries::{self, NativeJar};
use super::log_config;
use super::marker::InstallMarker;
use super::natives;
use crate::fs::Locks;
use crate::host::{Arch, Os};
use crate::instance::loader::ResolvedVersion;
use crate::instance::meta::AssetIndex;
use crate::instance::rules::{Environment, Features};
use crate::instance::{InstanceError, InstancePaths};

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
    paths: InstancePaths,
    downloader: Downloader,
    locks: Locks<String>,
}

impl Installer {
    pub(crate) fn new(paths: InstancePaths, downloader: Downloader) -> Self {
        Self {
            paths,
            downloader,
            locks: Locks::default(),
        }
    }

    #[tracing::instrument(skip_all, fields(id = %resolved.id, ?java_arch, force))]
    pub(crate) async fn install(
        &self,
        resolved: &ResolvedVersion,
        os: Os,
        java_arch: Arch,
        force: bool,
        on_progress: impl FnMut(Progress),
    ) -> Result<InstalledVersion, InstanceError> {
        let _guard = self.locks.acquire(&resolved.id).await;
        let environment = Environment {
            os,
            arch: java_arch,
            features: Features::default(),
        };
        let marker = InstallMarker {
            revision: revision(resolved)?,
            java_arch,
        };
        let marker_path = self.paths.installed_marker(&resolved.id);
        let index_ref = assets::index_ref(&resolved.info)?;
        let index_path = assets::index_path(&self.paths, index_ref)?;

        if !force
            && InstallMarker::read(&marker_path).await.as_ref() == Some(&marker)
            && let Some(index) = assets::read_index(&index_path).await?
        {
            let planned = self.plan(resolved, &environment, &index)?;
            let virtual_dir = self.virtual_dir(&index_ref.id, &index)?;
            if check::complete(&self.paths, resolved, &planned.jobs, virtual_dir.as_deref()).await {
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
            .run(planned.jobs.into_vec(), on_progress)
            .await?;
        natives::extract(&self.paths, &resolved.id, planned.natives).await?;
        if index.is_virtual {
            legacy_assets::copy_virtual(&self.paths, &index_ref.id, &index).await?;
        }
        client::link(&self.paths, resolved).await?;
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
    ) -> Result<Planned, InstanceError> {
        let mut jobs = Jobs::default();
        client::job(&self.paths, resolved, &mut jobs)?;
        let natives = libraries::jobs(
            &resolved.info.libraries,
            &self.paths.libraries,
            environment,
            &mut jobs,
        )?;
        assets::object_jobs(&self.paths, index, &mut jobs)?;
        let log_config = log_config::job(&self.paths, &resolved.info, &mut jobs)?;
        Ok(Planned {
            jobs,
            natives,
            log_config,
        })
    }

    fn virtual_dir(&self, id: &str, index: &AssetIndex) -> Result<Option<PathBuf>, InstanceError> {
        if index.is_virtual {
            single(&self.paths.virtual_assets(), id).map(Some)
        } else {
            Ok(None)
        }
    }
}

fn revision(resolved: &ResolvedVersion) -> Result<String, InstanceError> {
    let bytes = serde_json::to_vec(&resolved.info)
        .map_err(|error| InstanceError::Internal(error.to_string()))?;
    let digest = Sha256::digest(bytes);
    let hash: String = digest[..16]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok(format!("{INSTALL_REVISION}-{hash}"))
}
