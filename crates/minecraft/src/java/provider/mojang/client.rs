use std::path::Path;
use std::time::Duration;

use common::http::Client;

use super::index::{self, Entry, Index};
use super::manifest::Manifest;
use super::platform::platform;
use crate::host::Host;
use crate::java::catalog::Cache;
use crate::java::install::InstallPlan;
use crate::java::{JavaError, Release, RuntimeId, Vendor};

const INDEX_FILE: &str = "all.json";
const INDEX_TTL: Duration = Duration::from_secs(60 * 60);

pub(crate) struct Mojang {
    cache: Cache,
}

impl Mojang {
    pub(crate) fn new(http: Client, cache_root: &Path) -> Self {
        Self {
            cache: Cache::new(Vendor::Mojang, cache_root.join("mojang"), http),
        }
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub(crate) async fn releases(&self, host: Host) -> Result<Vec<Release>, JavaError> {
        let releases: Vec<Release> = self
            .entries(host)
            .await?
            .into_iter()
            .map(|(release, _)| release)
            .collect();
        tracing::debug!(count = releases.len(), "mojang releases resolved");
        Ok(releases)
    }

    #[tracing::instrument(level = "debug", skip(self))]
    pub(crate) async fn plan(
        &self,
        host: Host,
        id: &RuntimeId,
    ) -> Result<(Release, InstallPlan), JavaError> {
        let (release, entry) = self
            .entries(host)
            .await?
            .into_iter()
            .find(|(release, _)| release.id == *id)
            .ok_or_else(|| JavaError::NotFound(id.clone()))?;

        let manifest: Manifest = self
            .cache
            .json(
                &entry.manifest.url,
                &format!("manifests/{}.json", entry.manifest.sha1),
                None,
            )
            .await?;
        let plan = manifest.into_plan();
        tracing::debug!(
            files = plan.files.len(),
            directories = plan.directories.len(),
            links = plan.links.len(),
            "mojang install plan built"
        );
        Ok((release, plan))
    }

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
