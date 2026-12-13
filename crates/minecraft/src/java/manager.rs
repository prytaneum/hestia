use std::path::Path;

use common::download::{Downloader, Progress};
use common::http::Client;
use db::Database;

use super::install::Installer;
use super::provider::Providers;
use super::{
    JavaError, JavaPaths, ProbeReport, Release, Runtime, RuntimeId, Vendor, probe, registry,
    settings,
};
use crate::host::Host;

pub struct Java {
    db: Database,
    paths: JavaPaths,
    host: Option<Host>,
    providers: Providers,
    installer: Installer,
}

impl Java {
    pub fn new(db: Database, http: Client, downloader: Downloader, paths: JavaPaths) -> Self {
        let host = Host::current();
        tracing::info!(?host, root = %paths.root.display(), "java manager ready");
        Self {
            db,
            host,
            providers: Providers::new(http, &paths.cache),
            installer: Installer::new(paths.clone(), downloader),
            paths,
        }
    }

    pub async fn runtimes(&self) -> Result<Vec<Runtime>, JavaError> {
        registry::managed(&self.paths.root).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn catalog(&self, major: u32) -> Result<Vec<Release>, JavaError> {
        let host = self.host()?;
        let mut releases = Vec::new();
        let mut failure = None;
        for vendor in Vendor::order(self.vendor().await?) {
            match self.providers.releases(vendor, host, major).await {
                Ok(found) => releases.extend(found),
                Err(error) => {
                    tracing::warn!(%vendor, %error, "provider unavailable");
                    failure.get_or_insert(error);
                }
            }
        }
        match failure {
            Some(error) if releases.is_empty() => Err(error),
            _ => Ok(releases),
        }
    }

    pub async fn install(
        &self,
        id: &RuntimeId,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let (release, plan) = self.providers.plan(self.host()?, id).await?;
        self.installer.install(&release, plan, on_progress).await
    }

    pub async fn remove(&self, id: &RuntimeId) -> Result<(), JavaError> {
        self.installer.remove(id).await
    }

    pub async fn vendor(&self) -> Result<Vendor, JavaError> {
        settings::vendor(&self.db).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_vendor(&self, vendor: Vendor) -> Result<(), JavaError> {
        settings::set_vendor(&self.db, vendor).await
    }

    pub async fn probe(&self, executable: &Path) -> Result<ProbeReport, JavaError> {
        probe::probe(executable, &self.paths.probe_dir()).await
    }

    fn host(&self) -> Result<Host, JavaError> {
        self.host.ok_or(JavaError::UnsupportedPlatform)
    }
}
