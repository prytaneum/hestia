use std::future::Future;

use super::JavaProvider;
use crate::host::Host;
use crate::java::catalog::Cache;
use crate::java::install::{Archive, InstallPlan};
use crate::java::{JavaError, Release, RuntimeId, Vendor};

pub(crate) struct ArchiveRelease {
    pub release: Release,
    pub archive: Archive,
}

pub(crate) trait ArchiveProvider: Send + Sync + 'static {
    const VENDOR: Vendor;

    fn new(cache: Cache) -> Self;

    fn latest(
        &self,
        host: Host,
        major: u32,
    ) -> impl Future<Output = Result<Option<ArchiveRelease>, JavaError>> + Send;
}

impl<T: ArchiveProvider> JavaProvider for T {
    const VENDOR: Vendor = <T as ArchiveProvider>::VENDOR;

    fn new(cache: Cache) -> Self {
        <T as ArchiveProvider>::new(cache)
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
        let major = key.parse().map_err(|_| {
            JavaError::NotFound(RuntimeId::managed(<T as ArchiveProvider>::VENDOR, key))
        })?;
        let found = self
            .latest(host, major)
            .await?
            .ok_or(JavaError::NotAvailable { major })?;
        Ok((found.release, InstallPlan::Archive(found.archive)))
    }
}
