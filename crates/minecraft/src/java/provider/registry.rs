use std::path::{Path, PathBuf};

use common::http::Client;

use super::adoptium::Adoptium;
use super::java_provider::{ErasedProvider, JavaProvider};
use super::mojang::Mojang;
use super::zulu::Zulu;
use crate::core::host::Host;
use crate::java::download::Cache;
use crate::java::download::InstallPlan;
use crate::java::{JavaError, Release, RuntimeId, Vendor};

pub(crate) struct Providers {
    http: Client,
    cache_root: PathBuf,
    registered: Vec<Box<dyn ErasedProvider>>,
}

impl Providers {
    pub(crate) fn new(http: Client, cache_root: &Path) -> Self {
        let mut providers = Self {
            http,
            cache_root: cache_root.to_path_buf(),
            registered: Vec::new(),
        };
        providers.register::<Mojang>();
        providers.register::<Adoptium>();
        providers.register::<Zulu>();
        providers
    }

    pub(crate) async fn releases(
        &self,
        vendor: Vendor,
        host: Host,
        major: u32,
    ) -> Result<Vec<Release>, JavaError> {
        match self.get(vendor) {
            Some(provider) => provider.releases(host, major).await,
            None => Ok(Vec::new()),
        }
    }

    pub(crate) async fn plan(
        &self,
        host: Host,
        id: &RuntimeId,
    ) -> Result<(Release, InstallPlan), JavaError> {
        let not_found = || JavaError::NotFound(id.clone());
        let (vendor, key) = id.managed_parts().ok_or_else(not_found)?;
        self.get(vendor)
            .ok_or_else(not_found)?
            .plan(host, key)
            .await
    }

    fn register<P: JavaProvider>(&mut self) {
        let vendor = P::VENDOR;
        let cache = Cache::new(
            vendor,
            self.cache_root.join(vendor.to_string()),
            self.http.clone(),
        );
        self.registered.push(Box::new(P::new(cache)));
        tracing::debug!(%vendor, "java provider registered");
    }

    fn get(&self, vendor: Vendor) -> Option<&dyn ErasedProvider> {
        let found = self
            .registered
            .iter()
            .find(|provider| provider.vendor() == vendor)
            .map(AsRef::as_ref);
        if found.is_none() {
            tracing::warn!(%vendor, "no java provider registered for vendor");
        }
        found
    }
}
