use std::path::Path;

use common::http::Client;

use super::adoptium::Adoptium;
use super::java_provider::JavaProvider;
use super::mojang::Mojang;
use super::zulu::Zulu;
use crate::core::host::Host;
use crate::java::download::Cache;
use crate::java::download::InstallPlan;
use crate::java::{JavaError, Release, RuntimeId, Vendor};

pub(crate) struct Providers {
    registered: Vec<Box<dyn JavaProvider>>,
}

impl Providers {
    pub(crate) fn new(http: Client, cache_root: &Path) -> Self {
        let cache = |vendor: Vendor, http: Client| {
            Cache::new(vendor, cache_root.join(vendor.to_string()), http)
        };
        Self {
            registered: vec![
                Box::new(Mojang::new(cache(Vendor::Mojang, http.clone()))),
                Box::new(Adoptium::new(cache(Vendor::Adoptium, http.clone()))),
                Box::new(Zulu::new(cache(Vendor::Zulu, http))),
            ],
        }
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

    fn get(&self, vendor: Vendor) -> Option<&dyn JavaProvider> {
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
