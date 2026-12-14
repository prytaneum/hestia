use std::future::Future;
use std::pin::Pin;

use crate::core::host::Host;
use crate::java::download::Cache;
use crate::java::download::{Archive, InstallPlan};
use crate::java::{JavaError, Release, RuntimeId, Vendor};

pub(crate) trait JavaProvider: Send + Sync + 'static {
    const VENDOR: Vendor;

    fn new(cache: Cache) -> Self;

    fn releases(
        &self,
        host: Host,
        major: u32,
    ) -> impl Future<Output = Result<Vec<Release>, JavaError>> + Send;

    fn plan(
        &self,
        host: Host,
        key: &str,
    ) -> impl Future<Output = Result<(Release, InstallPlan), JavaError>> + Send;
}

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

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub(super) trait ErasedProvider: Send + Sync {
    fn vendor(&self) -> Vendor;

    fn releases(&self, host: Host, major: u32) -> BoxFuture<'_, Result<Vec<Release>, JavaError>>;

    fn plan<'a>(
        &'a self,
        host: Host,
        key: &'a str,
    ) -> BoxFuture<'a, Result<(Release, InstallPlan), JavaError>>;
}

impl<P: JavaProvider> ErasedProvider for P {
    fn vendor(&self) -> Vendor {
        P::VENDOR
    }

    fn releases(&self, host: Host, major: u32) -> BoxFuture<'_, Result<Vec<Release>, JavaError>> {
        Box::pin(JavaProvider::releases(self, host, major))
    }

    fn plan<'a>(
        &'a self,
        host: Host,
        key: &'a str,
    ) -> BoxFuture<'a, Result<(Release, InstallPlan), JavaError>> {
        Box::pin(JavaProvider::plan(self, host, key))
    }
}
