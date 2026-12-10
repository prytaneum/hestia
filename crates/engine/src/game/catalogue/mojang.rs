//! Fetching Mojang's piston-meta: the version manifest and a version's detail
//! JSON. [`minecraft::meta::mojang`] reads what comes back.

use anyhow::Result;
use minecraft::meta::mojang::{parse_manifest, ManifestEntry};
use proto::error::Service;
use proto::minecraft::{GameVersion, VersionKind};
use serde_json::Value;

use super::fetch_json;
use crate::net::hosts;

const MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

async fn manifest() -> Result<Vec<ManifestEntry>> {
    parse_manifest(&fetch_json(Service::Mojang, &hosts::mojang(), MANIFEST).await?)
}

pub async fn versions() -> Result<Vec<GameVersion>> {
    Ok(manifest()
        .await?
        .into_iter()
        .map(|e| GameVersion {
            stable: e.kind == VersionKind::Release,
            id: e.id,
            kind: e.kind,
        })
        .collect())
}

/// Fetch a version's detail JSON, resolving its id through the manifest.
pub async fn version_json(id: &str) -> Result<Value> {
    let entry = manifest()
        .await?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| proto::error::ErrorInfo::VersionNotFound {
            reference: id.to_string(),
        })?;
    fetch_json(Service::Mojang, &hosts::mojang(), &entry.url).await
}
