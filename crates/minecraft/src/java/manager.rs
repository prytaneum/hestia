use std::collections::HashSet;
use std::path::Path;

use common::download::{Downloader, Progress};
use common::http::Client;
use db::Database;

use super::discover::{self, custom, installed};
use super::download::Resolver;
use super::{
    JavaError, JavaPaths, ManagedJava, ProbeReport, Release, Requirement, Runtime, RuntimeId,
    Update, Vendor, settings,
};
use crate::core::fs;
use crate::core::host::Arch;

pub struct Java {
    db: Database,
    managed: ManagedJava,
}

impl Java {
    pub fn new(db: Database, http: Client, downloader: Downloader, paths: JavaPaths) -> Self {
        Self {
            db,
            managed: ManagedJava::new(http, downloader, paths),
        }
    }

    pub async fn runtimes(&self) -> Result<Vec<Runtime>, JavaError> {
        let mut runtimes: Vec<Runtime> = installed::installed(&self.managed.paths.root)
            .await?
            .iter()
            .map(installed::Installed::runtime)
            .collect();
        runtimes.extend(custom::list(&self.db).await?);
        Ok(runtimes)
    }

    pub async fn detect(&self) -> Result<Vec<Runtime>, JavaError> {
        let mut known = HashSet::new();
        for runtime in self.runtimes().await? {
            known.insert(
                fs::canonical(&runtime.executable)
                    .await
                    .unwrap_or(runtime.executable),
            );
        }
        Ok(discover::scan(&self.managed.paths.probe_dir(), &known).await)
    }

    pub async fn add_custom(&self, path: &Path) -> Result<Runtime, JavaError> {
        custom::add(&self.db, &self.managed.paths.probe_dir(), path).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn catalog(&self, major: u32) -> Result<Vec<Release>, JavaError> {
        self.resolver().await?.catalog(major).await
    }

    pub async fn install(
        &self,
        id: &RuntimeId,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let (release, plan) = self.resolver().await?.plan(id).await?;
        self.managed
            .installer
            .install(&release, plan, on_progress)
            .await
    }

    pub async fn ensure(
        &self,
        requirement: &Requirement,
        arch: Arch,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let vendor = self.vendor().await?;
        self.managed
            .ensure(requirement, arch, vendor, on_progress)
            .await
    }

    #[tracing::instrument(skip(self))]
    pub async fn updates(&self) -> Result<Vec<Update>, JavaError> {
        let resolver = self.resolver().await?;
        let mut updates = Vec::new();
        for installed in installed::installed(&self.managed.paths.root).await? {
            let marker = installed.marker;
            match resolver.latest(&marker).await {
                Ok(Some(available)) if available.revision != marker.revision => {
                    tracing::info!(id = %marker.id, from = %marker.revision, to = %available.revision, "runtime update available");
                    updates.push(Update {
                        runtime: marker.id,
                        installed: marker.version,
                        available,
                    });
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(id = %marker.id, %error, "failed to check runtime for updates");
                }
            }
        }
        Ok(updates)
    }

    #[tracing::instrument(skip_all, fields(id = %id))]
    pub async fn update(
        &self,
        id: &RuntimeId,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let installed = installed::installed(&self.managed.paths.root).await?;
        if !installed.iter().any(|installed| installed.marker.id == *id) {
            return Err(JavaError::NotFound(id.clone()));
        }
        self.install(id, on_progress).await
    }

    pub async fn remove(&self, id: &RuntimeId) -> Result<(), JavaError> {
        if id.custom_id().is_some() {
            custom::remove(&self.db, id).await
        } else {
            self.managed.installer.remove(id).await
        }
    }

    pub async fn vendor(&self) -> Result<Vendor, JavaError> {
        settings::vendor(&self.db).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn set_vendor(&self, vendor: Vendor) -> Result<(), JavaError> {
        settings::set_vendor(&self.db, vendor).await
    }

    pub async fn probe(&self, executable: &Path) -> Result<ProbeReport, JavaError> {
        discover::probe(executable, &self.managed.paths.probe_dir()).await
    }

    async fn resolver(&self) -> Result<Resolver<'_>, JavaError> {
        self.managed.resolver(self.vendor().await?)
    }
}
