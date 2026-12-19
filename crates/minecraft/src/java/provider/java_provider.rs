use std::future::Future;

use async_trait::async_trait;

use crate::core::host::Host;
use crate::java::download::{Archive, InstallPlan};
use crate::java::{JavaError, Release, RuntimeId, Vendor};

#[async_trait]
pub(crate) trait JavaProvider: Send + Sync {
    fn vendor(&self) -> Vendor;

    async fn releases(&self, host: Host, major: u32) -> Result<Vec<Release>, JavaError>;

    async fn plan(&self, host: Host, key: &str) -> Result<(Release, InstallPlan), JavaError>;
}

pub(crate) struct ArchiveRelease {
    pub release: Release,
    pub archive: Archive,
}

pub(crate) trait ArchiveProvider: Send + Sync {
    const VENDOR: Vendor;

    fn latest(
        &self,
        host: Host,
        major: u32,
    ) -> impl Future<Output = Result<Option<ArchiveRelease>, JavaError>> + Send;
}

#[async_trait]
impl<T: ArchiveProvider> JavaProvider for T {
    fn vendor(&self) -> Vendor {
        T::VENDOR
    }

    async fn releases(&self, host: Host, major: u32) -> Result<Vec<Release>, JavaError> {
        Ok(self
            .latest(host, major)
            .await?
            .map(|found| found.release)
            .into_iter()
            .collect())
    }

    async fn plan(&self, host: Host, key: &str) -> Result<(Release, InstallPlan), JavaError> {
        let major = key
            .parse()
            .map_err(|_| JavaError::NotFound(RuntimeId::managed(T::VENDOR, key)))?;
        let found = self
            .latest(host, major)
            .await?
            .ok_or(JavaError::NotAvailable { major })?;
        Ok((found.release, InstallPlan::Archive(found.archive)))
    }
}
