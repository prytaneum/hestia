use std::time::Duration;

use super::{Manifest, ManifestEntry, VersionInfo};
use crate::cache::Cache;
use crate::instance::{GameVersion, InstanceError};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const MANIFEST_FILE: &str = "version_manifest_v2.json";
const MANIFEST_TTL: Duration = Duration::from_secs(10 * 60);

pub(crate) struct Versions {
    cache: Cache,
}

impl Versions {
    pub(crate) fn new(cache: Cache) -> Self {
        Self { cache }
    }

    pub(crate) async fn list(&self) -> Result<Vec<GameVersion>, InstanceError> {
        Ok(self
            .manifest(Some(MANIFEST_TTL))
            .await?
            .versions
            .iter()
            .map(ManifestEntry::game_version)
            .collect())
    }

    pub(crate) async fn find(&self, id: &str) -> Result<ManifestEntry, InstanceError> {
        let find = |manifest: Manifest| manifest.versions.into_iter().find(|entry| entry.id == id);
        if let Some(entry) = find(self.manifest(Some(MANIFEST_TTL)).await?) {
            return Ok(entry);
        }
        tracing::debug!(id, "version missing from cached manifest, refreshing");
        find(self.manifest(Some(Duration::ZERO)).await?)
            .ok_or_else(|| InstanceError::VersionNotFound(id.to_owned()))
    }

    pub(crate) async fn info(&self, entry: &ManifestEntry) -> Result<VersionInfo, InstanceError> {
        if entry.sha1.is_empty() || !entry.sha1.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(InstanceError::UnsafePath(entry.sha1.clone()));
        }
        Ok(self
            .cache
            .json(&entry.url, &format!("versions/{}.json", entry.sha1), None)
            .await?)
    }

    async fn manifest(&self, ttl: Option<Duration>) -> Result<Manifest, InstanceError> {
        Ok(self.cache.json(MANIFEST_URL, MANIFEST_FILE, ttl).await?)
    }
}
