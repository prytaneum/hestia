use common::download::{Downloader, Progress};
use common::http::Client;

use super::discover::installed;
use super::download::{InstallPlan, Installer, Resolver, select};
use super::provider::Providers;
use super::{JavaError, JavaPaths, Requirement, Runtime, RuntimeId, Vendor};
use crate::core::host::{Arch, Host};

pub struct ManagedJava {
    pub(super) paths: JavaPaths,
    pub(super) installer: Installer,
    host: Option<Host>,
    providers: Providers,
}

impl ManagedJava {
    pub fn new(http: Client, downloader: Downloader, paths: JavaPaths) -> Self {
        let host = Host::current();
        tracing::info!(?host, root = %paths.root.display(), "java manager ready");
        Self {
            host,
            providers: Providers::new(http, &paths.cache),
            installer: Installer::new(paths.clone(), downloader),
            paths,
        }
    }

    pub async fn majors(&self) -> Result<Vec<u32>, JavaError> {
        self.providers.majors().await
    }

    #[tracing::instrument(skip_all, fields(major = requirement.major, component = ?requirement.component, %arch))]
    pub async fn ensure(
        &self,
        requirement: &Requirement,
        arch: Arch,
        vendor: Vendor,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let native = self.host.ok_or(JavaError::UnsupportedPlatform)?;
        let host = std::iter::once(native)
            .chain(native.emulated())
            .find(|host| host.arch == arch)
            .ok_or(JavaError::UnsupportedPlatform)?;
        let resolver = Resolver::exact(&self.providers, host, vendor);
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

    #[tracing::instrument(skip(self, on_progress))]
    pub async fn jdk(
        &self,
        major: u32,
        on_progress: impl FnMut(Progress),
    ) -> Result<Runtime, JavaError> {
        let id = RuntimeId::jdk(major);
        let installed = installed::installed(&self.paths.root).await?;
        if let Some(found) = installed.iter().find(|installed| installed.marker.id == id) {
            return Ok(found.runtime());
        }
        let native = self.host.ok_or(JavaError::UnsupportedPlatform)?;
        for host in std::iter::once(native).chain(native.emulated()) {
            if let Some(found) = self.providers.jdk(host, major).await? {
                let plan = InstallPlan::Archive(found.archive);
                return self
                    .installer
                    .install(&found.release, plan, on_progress)
                    .await;
            }
        }
        Err(JavaError::NotAvailable { major })
    }

    pub(super) fn resolver(&self, vendor: Vendor) -> Result<Resolver<'_>, JavaError> {
        let host = self.host.ok_or(JavaError::UnsupportedPlatform)?;
        Ok(Resolver::new(&self.providers, host, vendor))
    }
}
