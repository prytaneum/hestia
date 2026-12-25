use std::path::Path;

use common::http::Client;

use super::adoptium::Adoptium;
use super::java_provider::{ArchiveRelease, JavaProvider};
use super::mojang::Mojang;
use super::zulu::Zulu;
use crate::core::host::Host;
use crate::java::download::Cache;
use crate::java::download::InstallPlan;
use crate::java::{JavaError, Release, RuntimeId, Vendor};

pub(crate) struct Providers {
    mojang: Mojang,
    adoptium: Adoptium,
    zulu: Zulu,
}

impl Providers {
    pub(crate) fn new(http: Client, cache_root: &Path) -> Self {
        let cache = |vendor: Vendor, http: Client| {
            Cache::new(vendor, cache_root.join(vendor.to_string()), http)
        };
        Self {
            mojang: Mojang::new(cache(Vendor::Mojang, http.clone())),
            adoptium: Adoptium::new(cache(Vendor::Adoptium, http.clone())),
            zulu: Zulu::new(cache(Vendor::Zulu, http)),
        }
    }

    pub(crate) async fn releases(
        &self,
        vendor: Vendor,
        host: Host,
        major: u32,
    ) -> Result<Vec<Release>, JavaError> {
        self.get(vendor).releases(host, major).await
    }

    pub(crate) async fn plan(
        &self,
        host: Host,
        id: &RuntimeId,
    ) -> Result<(Release, InstallPlan), JavaError> {
        let (vendor, key) = id
            .managed_parts()
            .ok_or_else(|| JavaError::NotFound(id.clone()))?;
        self.get(vendor).plan(host, key).await
    }

    pub(crate) async fn majors(&self) -> Result<Vec<u32>, JavaError> {
        self.adoptium.majors().await
    }

    pub(crate) async fn jdk(
        &self,
        host: Host,
        major: u32,
    ) -> Result<Option<ArchiveRelease>, JavaError> {
        self.adoptium.jdk(host, major).await
    }

    fn get(&self, vendor: Vendor) -> &dyn JavaProvider {
        match vendor {
            Vendor::Mojang => &self.mojang,
            Vendor::Adoptium => &self.adoptium,
            Vendor::Zulu => &self.zulu,
        }
    }
}
