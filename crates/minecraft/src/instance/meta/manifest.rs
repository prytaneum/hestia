use chrono::{DateTime, Utc};
use serde::Deserialize;

use crate::instance::{GameVersion, VersionKind};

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
