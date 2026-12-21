use std::collections::HashSet;
use std::path::Path;

use common::download::{Downloader, Progress};
use common::http::Client;
use db::Database;

use super::discover::{self, custom, installed};
use super::download::{Installer, Resolver, select};
use super::provider::Providers;
use super::{
    JavaError, JavaPaths, ProbeReport, Release, Requirement, Runtime, RuntimeId, Update, Vendor,
    settings,
};
use crate::core::fs;
use crate::core::host::{Arch, Host};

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
        let mut runtimes: Vec<Runtime> = installed::installed(&self.paths.root)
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
        Ok(discover::scan(&self.paths.probe_dir(), &known).await)
    }

    pub async fn add_custom(&self, path: &Path) -> Result<Runtime, JavaError> {
        custom::add(&self.db, &self.paths.probe_dir(), path).await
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
        self.installer.install(&release, plan, on_progress).await
    }

    #[tracing::instrument(skip_all, fields(major = requirement.major, component = ?requirement.component, %arch))]
    pub async fn ensure(
        &self,
        requirement: &Requirement,
        arch: Arch,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let native = self.host.ok_or(JavaError::UnsupportedPlatform)?;
        let host = std::iter::once(native)
            .chain(native.emulated())
            .find(|host| host.arch == arch)
            .ok_or(JavaError::UnsupportedPlatform)?;
        let resolver = Resolver::exact(&self.providers, host, self.vendor().await?);
        let preferred = requirement.preferred_id();

        let installed: Vec<_> = installed::installed(&self.paths.root)
            .await?
            .into_iter()
            .filter(|installed| {
                installed.marker.major == requirement.major && installed.marker.arch == arch
            })
            .collect();
        if let Some(found) = select(
            &installed,
            resolver.order(),
            preferred.as_ref(),
            |installed| (installed.marker.vendor, &installed.marker.id),
        ) {
            tracing::info!(id = %found.marker.id, "requirement satisfied by installed runtime");
            return Ok(found.runtime());
        }

        let release = resolver
            .best(requirement)
            .await?
            .ok_or(JavaError::NotAvailable {
                major: requirement.major,
            })?;
        tracing::info!(id = %release.id, "installing runtime to satisfy requirement");
        let (release, plan) = resolver.plan(&release.id).await?;
        self.installer.install(&release, plan, on_progress).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn updates(&self) -> Result<Vec<Update>, JavaError> {
        let resolver = self.resolver().await?;
        let mut updates = Vec::new();
        for installed in installed::installed(&self.paths.root).await? {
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
        let installed = installed::installed(&self.paths.root).await?;
        if !installed.iter().any(|installed| installed.marker.id == *id) {
            return Err(JavaError::NotFound(id.clone()));
        }
        self.install(id, on_progress).await
    }

    pub async fn remove(&self, id: &RuntimeId) -> Result<(), JavaError> {
        if id.custom_id().is_some() {
            custom::remove(&self.db, id).await
        } else {
            self.installer.remove(id).await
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
        discover::probe(executable, &self.paths.probe_dir()).await
    }

    async fn resolver(&self) -> Result<Resolver<'_>, JavaError> {
        let host = self.host.ok_or(JavaError::UnsupportedPlatform)?;
        Ok(Resolver::new(&self.providers, host, self.vendor().await?))
    }
}
