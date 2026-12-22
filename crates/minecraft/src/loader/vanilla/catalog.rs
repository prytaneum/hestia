use std::time::Duration;
use ts_rs::TS;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::core::cache::Cache;
use crate::game::{GameError, VersionInfo};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const MANIFEST_FILE: &str = "version_manifest_v2.json";
const MANIFEST_TTL: Duration = Duration::from_secs(10 * 60);

pub(crate) struct Catalog {
    cache: Cache,
}

impl Catalog {
    pub(crate) fn new(cache: Cache) -> Self {
        Self { cache }
    }

    pub(crate) async fn list(&self) -> Result<Vec<GameVersion>, GameError> {
        Ok(self
            .manifest(Some(MANIFEST_TTL))
            .await?
            .versions
            .iter()
            .map(ManifestEntry::game_version)
            .collect())
    }

    pub(crate) async fn find(&self, id: &str) -> Result<ManifestEntry, GameError> {
        let find = |manifest: Manifest| manifest.versions.into_iter().find(|entry| entry.id == id);
        if let Some(entry) = find(self.manifest(Some(MANIFEST_TTL)).await?) {
            return Ok(entry);
        }
        tracing::debug!(id, "version missing from cached manifest, refreshing");
        find(self.manifest(Some(Duration::ZERO)).await?)
            .ok_or_else(|| GameError::VersionNotFound(id.to_owned()))
    }

    pub(crate) async fn info(&self, entry: &ManifestEntry) -> Result<VersionInfo, GameError> {
        if entry.sha1.is_empty() || !entry.sha1.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(GameError::UnsafePath(entry.sha1.clone()));
        }
        Ok(self
            .cache
            .json(&entry.url, &format!("versions/{}.json", entry.sha1), None)
            .await?)
    }

    async fn manifest(&self, ttl: Option<Duration>) -> Result<Manifest, GameError> {
        Ok(self.cache.json(MANIFEST_URL, MANIFEST_FILE, ttl).await?)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct Manifest {
    pub versions: Vec<ManifestEntry>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManifestEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: VersionKind,
    pub url: String,
    pub release_time: DateTime<Utc>,
    pub sha1: String,
}

impl ManifestEntry {
    pub(crate) fn game_version(&self) -> GameVersion {
        GameVersion {
            id: self.id.clone(),
            kind: self.kind,
            released: self.release_time,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum VersionKind {
    Release,
    Snapshot,
    OldBeta,
    OldAlpha,
    #[serde(other)]
    Other,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct GameVersion {
    pub id: String,
    pub kind: VersionKind,
    pub released: DateTime<Utc>,
}
