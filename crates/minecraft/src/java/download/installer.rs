use std::path::{Path, PathBuf};
use std::time::Instant;

use common::download::{Downloader, Progress};

use super::{InstallPlan, Marker, extract, files};
use crate::core::fs::{self, Locks};
use crate::java::discover::{locate, probe};
use crate::java::{JavaError, JavaPaths, Release, Runtime, RuntimeId, Vendor};

pub(crate) struct Installer {
    paths: JavaPaths,
    downloader: Downloader,
    locks: Locks<RuntimeId>,
}

impl Installer {
    pub(crate) fn new(paths: JavaPaths, downloader: Downloader) -> Self {
        Self {
            paths,
            downloader,
            locks: Locks::default(),
        }
    }

    #[tracing::instrument(skip_all, fields(id = %release.id, revision = %release.revision))]
    pub(crate) async fn install(
        &self,
        release: &Release,
        plan: InstallPlan,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let target = self.target(&release.id)?;
        let _guard = self.locks.acquire(&release.id).await;
        if let Some(marker) = Marker::read(&target).await
            && marker.revision == release.revision
        {
            tracing::info!("runtime already installed");
            return Ok(marker.runtime(&target));
        }

        let started = Instant::now();
        let staged = staging_dir(&self.paths.staging, "install", release.id.as_str());
        tracing::info!(staged = %staged.display(), "installing runtime");
        let marker = match self.build(release, plan, &staged, on_progress).await {
            Ok(marker) => marker,
            Err(error) => {
                tracing::warn!(%error, "runtime install failed");
                fs::discard(&staged).await;
                return Err(error);
            }
        };

        let trash = staging_dir(&self.paths.staging, "replaced", release.id.as_str());
        if let Err(error) = fs::commit(&staged, &target, &trash)
            .await
            .map_err(JavaError::io(&target))
        {
            tracing::warn!(%error, "runtime commit failed");
            fs::discard(&staged).await;
            return Err(error);
        }
        tracing::info!(
            version = %marker.version,
            path = %target.display(),
            elapsed = ?started.elapsed(),
            "runtime installed"
        );
        Ok(marker.runtime(&target))
    }

    #[tracing::instrument(skip(self))]
    pub(crate) async fn remove(&self, id: &RuntimeId) -> Result<(), JavaError> {
        let target = self.target(id)?;
        let _guard = self.locks.acquire(id).await;
        if Marker::read(&target).await.is_none() {
            return Err(JavaError::NotFound(id.clone()));
        }
        let trash = staging_dir(&self.paths.staging, "removed", id.as_str());
        fs::retire(&target, &trash)
            .await
            .map_err(JavaError::io(&target))?;
        tracing::info!("runtime removed");
        Ok(())
    }

    fn target(&self, id: &RuntimeId) -> Result<PathBuf, JavaError> {
        if fs::is_single(id.as_str()) {
            Ok(self.paths.root.join(id.as_str()))
        } else {
            tracing::warn!(%id, "rejected runtime id that is not a plain directory name");
            Err(JavaError::NotFound(id.clone()))
        }
    }

    async fn build(
        &self,
        release: &Release,
        plan: InstallPlan,
        staged: &Path,
        on_progress: impl FnMut(Progress),
    ) -> Result<Marker, JavaError> {
        stage(staged, release.vendor, plan, &self.downloader, on_progress).await?;

        let executable = locate(staged)
            .await
            .ok_or_else(|| JavaError::InvalidRuntime {
                path: staged.to_path_buf(),
                reason: "no java executable found".to_owned(),
            })?;
        let report = probe(&staged.join(&executable), &self.paths.probe_dir()).await?;
        if report.major != release.major {
            return Err(JavaError::InvalidRuntime {
                path: staged.join(&executable),
                reason: format!("expected Java {}, found {}", release.major, report.major),
            });
        }

        let marker = Marker {
            id: release.id.clone(),
            vendor: release.vendor,
            major: report.major,
            version: report.version,
            java_vendor: report.vendor,
            arch: report.arch,
            executable,
            revision: release.revision.clone(),
        };
        marker.write(staged).await?;
        Ok(marker)
    }
}

async fn stage(
    dir: &Path,
    vendor: Vendor,
    plan: InstallPlan,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), JavaError> {
    match plan {
        InstallPlan::Files(tree) => files::stage(dir, vendor, tree, downloader, on_progress).await,
        InstallPlan::Archive(archive) => {
            extract::stage(dir, archive, downloader, on_progress).await
        }
    }
}

fn staging_dir(staging: &Path, label: &str, id: &str) -> PathBuf {
    staging.join(format!("java-{label}-{id}-{}", uuid::Uuid::new_v4()))
}
