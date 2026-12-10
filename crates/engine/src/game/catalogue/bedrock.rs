//! Fetching the Bedrock Dedicated Server catalogue: Mojang's download links and
//! the Bedrock-OSS feed. [`minecraft::meta::bedrock`] reads and merges them.

use anyhow::Result;
use minecraft::meta::bedrock::{host, merge, parse_feed, parse_links, resolve_url, Build, Host};
use proto::error::{ErrorInfo, Service, Unsupported};
use proto::minecraft::{GameVersion, VersionKind};

use super::fetch_json;
use crate::net::hosts;

const LINKS: &str = "https://net-secondary.web.minecraft-services.net/api/v1.0/download/links";
const FEED: &str = "https://raw.githubusercontent.com/Bedrock-OSS/BDS-Versions/main/versions.json";

/// Newest first, stable and preview interleaved by version number.
pub async fn versions() -> Result<Vec<GameVersion>> {
    let Some(host) = host() else {
        return Ok(Vec::new());
    };
    let (builds, _) = catalogue(host).await?;
    Ok(builds
        .into_iter()
        .map(|build| GameVersion {
            id: build.id,
            kind: if build.preview {
                VersionKind::Snapshot
            } else {
                VersionKind::Release
            },
            stable: !build.preview,
        })
        .collect())
}

pub async fn download_url(version: &str) -> Result<String> {
    let host = host().ok_or(ErrorInfo::UnsupportedOperation {
        reason: Unsupported::BedrockHost,
    })?;
    let (builds, cdn_root) = catalogue(host).await?;
    let build = builds
        .iter()
        .find(|build| build.id == version)
        .ok_or_else(|| ErrorInfo::VersionNotFound {
            reference: version.to_string(),
        })?;
    resolve_url(host, build, cdn_root.as_deref())
}

async fn catalogue(host: Host) -> Result<(Vec<Build>, Option<String>)> {
    let policy = hosts::bedrock_catalogue();
    let (links, feed) = tokio::join!(
        fetch_json(Service::Mojang, &policy, LINKS),
        fetch_json(Service::BedrockVersions, &policy, FEED)
    );
    let links = links
        .and_then(|body| parse_links(&body, host))
        .map_err(|error| tracing::warn!(%error, "bedrock: Mojang download links unavailable"))
        .ok();
    let feed = feed
        .and_then(|body| parse_feed(&body, host))
        .map_err(|error| tracing::warn!(%error, "bedrock: version feed unavailable"))
        .ok();
    if links.is_none() && feed.is_none() {
        anyhow::bail!("no Bedrock Dedicated Server catalogue is reachable");
    }
    let cdn_root = feed.as_ref().map(|feed| feed.cdn_root.clone());
    let builds = merge(feed, links.unwrap_or_default());
    tracing::debug!(count = builds.len(), "bedrock: merged catalogue");
    Ok((builds, cdn_root))
}
