use std::time::Duration;

use super::index::{self, Entry, Index};
use super::manifest::Manifest;
use super::platform::platform;
use crate::host::Host;
use crate::java::catalog::Cache;
use crate::java::install::InstallPlan;
use crate::java::provider::JavaProvider;
use crate::java::{JavaError, Release, RuntimeId, Vendor};

const INDEX_FILE: &str = "all.json";
const INDEX_TTL: Duration = Duration::from_secs(60 * 60);

pub(crate) struct Mojang {
    cache: Cache,
}

impl JavaProvider for Mojang {
    const VENDOR: Vendor = Vendor::Mojang;

    fn new(cache: Cache) -> Self {
        Self { cache }
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn releases(&self, host: Host, major: u32) -> Result<Vec<Release>, JavaError> {
        let mut releases: Vec<Release> = self
            .entries(host)
            .await?
            .into_iter()
            .map(|(release, _)| release)
            .filter(|release| release.major == major)
            .collect();
        releases.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
        tracing::debug!(count = releases.len(), "mojang releases resolved");
        Ok(releases)
    }

    #[tracing::instrument(level = "debug", skip(self))]
    async fn plan(&self, host: Host, key: &str) -> Result<(Release, InstallPlan), JavaError> {
        let id = RuntimeId::managed(Self::VENDOR, key);
        let (release, entry) = self
            .entries(host)
            .await?
            .into_iter()
            .find(|(release, _)| release.id == id)
            .ok_or(JavaError::NotFound(id))?;

        let manifest: Manifest = self
            .cache
            .json(
                &entry.manifest.url,
                &format!("manifests/{}.json", entry.manifest.sha1),
                None,
            )
            .await?;
        tracing::debug!(files = manifest.len(), "mojang manifest loaded");
        Ok((release, manifest.into_plan()))
    }
}

impl Mojang {
    async fn entries(&self, host: Host) -> Result<Vec<(Release, Entry)>, JavaError> {
        let Some(platform) = platform(host) else {
            tracing::debug!(?host, "mojang has no runtimes for this host");
            return Ok(Vec::new());
        };
        let mut index: Index = self
            .cache
            .json(index::URL, INDEX_FILE, Some(INDEX_TTL))
            .await?;
        let Some(components) = index.remove(platform) else {
            return Ok(Vec::new());
        };

        Ok(components
            .into_iter()
            .filter(|(component, _)| index::is_runtime(component))
            .filter_map(|(component, entries)| {
                let entry = entries.into_iter().next()?;
                Some((release(&component, &entry)?, entry))
            })
            .collect())
    }
}

fn release(component: &str, entry: &Entry) -> Option<Release> {
    Some(Release {
        id: RuntimeId::managed(Vendor::Mojang, component),
        vendor: Vendor::Mojang,
        major: index::major(&entry.version.name)?,
        version: entry.version.name.clone(),
        revision: entry.manifest.sha1.clone(),
    })
}
