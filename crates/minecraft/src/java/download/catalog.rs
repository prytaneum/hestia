use std::path::PathBuf;
use std::time::Duration;

use common::http::Client;
use serde::de::DeserializeOwned;

use super::{InstallPlan, Marker};
use crate::core::cache::{self, FetchError};
use crate::core::host::Host;
use crate::java::provider::Providers;
use crate::java::{JavaError, Release, Requirement, RuntimeId, Vendor};

pub(crate) struct Resolver<'a> {
    providers: &'a Providers,
    hosts: Vec<Host>,
    order: Vec<Vendor>,
}

impl<'a> Resolver<'a> {
    pub(crate) fn new(providers: &'a Providers, host: Host, preferred: Vendor) -> Self {
        Self {
            providers,
            hosts: std::iter::once(host).chain(host.emulated()).collect(),
            order: Vendor::order(preferred),
        }
    }

    pub(crate) fn exact(providers: &'a Providers, host: Host, preferred: Vendor) -> Self {
        Self {
            providers,
            hosts: vec![host],
            order: Vendor::order(preferred),
        }
    }

    pub(crate) fn order(&self) -> &[Vendor] {
        &self.order
    }

    pub(crate) async fn catalog(&self, major: u32) -> Result<Vec<Release>, JavaError> {
        let mut releases = Vec::new();
        let mut failure = None;
        for &vendor in &self.order {
            match self.vendor_releases(vendor, major).await {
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

    pub(crate) async fn best(
        &self,
        requirement: &Requirement,
    ) -> Result<Option<Release>, JavaError> {
        let releases = self.catalog(requirement.major).await?;
        let preferred = requirement.preferred_id();
        Ok(
            select(&releases, &self.order, preferred.as_ref(), |release| {
                (release.vendor, &release.id)
            })
            .cloned(),
        )
    }

    pub(crate) async fn plan(&self, id: &RuntimeId) -> Result<(Release, InstallPlan), JavaError> {
        let mut unavailable = None;
        for &host in &self.hosts {
            match self.providers.plan(host, id).await {
                Ok(found) => {
                    self.note_emulation(host);
                    return Ok(found);
                }
                Err(error @ (JavaError::NotFound(_) | JavaError::NotAvailable { .. })) => {
                    unavailable = Some(error);
                }
                Err(error) => return Err(error),
            }
        }
        Err(unavailable.unwrap_or_else(|| JavaError::NotFound(id.clone())))
    }

    pub(crate) async fn latest(&self, marker: &Marker) -> Result<Option<Release>, JavaError> {
        let host = self
            .hosts
            .iter()
            .copied()
            .find(|host| host.arch == marker.arch)
            .unwrap_or(self.hosts[0]);
        Ok(self
            .providers
            .releases(marker.vendor, host, marker.major)
            .await?
            .into_iter()
            .find(|release| release.id == marker.id))
    }

    async fn vendor_releases(&self, vendor: Vendor, major: u32) -> Result<Vec<Release>, JavaError> {
        for &host in &self.hosts {
            let found = self.providers.releases(vendor, host, major).await?;
            if !found.is_empty() {
                self.note_emulation(host);
                return Ok(found);
            }
        }
        Ok(Vec::new())
    }

    fn note_emulation(&self, host: Host) {
        if host != self.hosts[0] {
            tracing::info!(native = ?self.hosts[0], emulated = ?host, "using emulated runtime");
        }
    }
}

pub(crate) fn select<'a, T>(
    candidates: &'a [T],
    order: &[Vendor],
    preferred: Option<&RuntimeId>,
    identify: impl Fn(&T) -> (Vendor, &RuntimeId),
) -> Option<&'a T> {
    order.iter().find_map(|vendor| {
        let mut of_vendor = candidates
            .iter()
            .filter(|candidate| identify(candidate).0 == *vendor)
            .peekable();
        let first = of_vendor.peek().copied();
        of_vendor
            .find(|candidate| Some(identify(candidate).1) == preferred)
            .or(first)
    })
}

pub(crate) struct Cache {
    vendor: Vendor,
    inner: cache::Cache,
}

impl Cache {
    pub(crate) fn new(vendor: Vendor, dir: PathBuf, http: Client) -> Self {
        Self {
            vendor,
            inner: cache::Cache::new(dir, http),
        }
    }

    pub(crate) async fn json<T: DeserializeOwned>(
        &self,
        url: &str,
        name: &str,
        ttl: Option<Duration>,
    ) -> Result<T, JavaError> {
        self.inner
            .json(url, name, ttl)
            .await
            .map_err(|error| self.error(error))
    }

    fn error(&self, error: FetchError) -> JavaError {
        let vendor = self.vendor;
        match error {
            FetchError::Network(source) => JavaError::Network { vendor, source },
            FetchError::Service { status, body } => JavaError::Service {
                vendor,
                status,
                body,
            },
            FetchError::InvalidResponse(source) => JavaError::InvalidResponse { vendor, source },
        }
    }
}
