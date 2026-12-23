use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use common::download::{Checksum, Job};
use serde::Deserialize;

use super::JvmHost;
use super::host::{PLUGINS, profile};
use crate::core::cache::FetchError;
use crate::loader::GameVersion;
use crate::server::ServerError;
use crate::server::provider::{
    Launch, ServerProvider, Setup, SoftwareProfile, SoftwareVersion, WorldLayout,
};

const ID: &str = "purpur";
const API_URL: &str = "https://api.purpurmc.org/v2/purpur";
const SUCCESS: &str = "SUCCESS";
const LISTING_TTL: Duration = Duration::from_secs(10 * 60);

pub(super) struct Purpur {
    profile: SoftwareProfile,
    host: Arc<JvmHost>,
}

#[derive(Deserialize)]
struct Listing {
    versions: HashSet<String>,
}

#[derive(Deserialize)]
struct Version {
    builds: Builds,
}

#[derive(Deserialize)]
struct Builds {
    all: Vec<BuildEntry>,
}

#[derive(Deserialize)]
struct BuildEntry {
    build: String,
    result: String,
}

#[derive(Deserialize)]
struct Build {
    md5: String,
}

impl Purpur {
    pub(super) fn new(host: Arc<JvmHost>) -> Self {
        let loaders = &["purpur", "paper", "spigot", "bukkit"];
        Self {
            profile: SoftwareProfile {
                worlds: WorldLayout::Bukkit,
                ..profile(ID, "Purpur", PLUGINS, loaders)
            },
            host,
        }
    }
}

#[async_trait]
impl ServerProvider for Purpur {
    fn profile(&self) -> &SoftwareProfile {
        &self.profile
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        let listing: Listing = self
            .host
            .cache
            .json(API_URL, &format!("{ID}/versions.json"), Some(LISTING_TTL))
            .await?;
        self.host.supported(&listing.versions).await
    }

    async fn default_properties(
        &self,
        game: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, ServerError> {
        self.host.default_properties(game).await
    }

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.host.game(game).await?;
        let version: Result<Version, _> = self
            .host
            .cache
            .json(
                &format!("{API_URL}/{game}?detailed=true"),
                &format!("{ID}/{game}.json"),
                Some(LISTING_TTL),
            )
            .await;
        let builds = match version {
            Err(FetchError::Service { status: 404, .. }) => Vec::new(),
            version => version?.builds.all,
        };
        let versions: Vec<_> = builds
            .into_iter()
            .rev()
            .filter(|entry| entry.result == SUCCESS)
            .map(|entry| SoftwareVersion {
                id: entry.build,
                stable: true,
            })
            .collect();
        if versions.is_empty() {
            return Err(ServerError::no_server(ID, game));
        }
        Ok(versions)
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let game = setup.game_version;
        let id = setup.required_version(ID)?;
        let url = format!("{API_URL}/{game}/{id}");
        let build: Build = self
            .host
            .cache
            .json(&url, &format!("{ID}/{game}/{id}.json"), None)
            .await?;
        let job = Job::new(format!("{url}/download"), self.host.build_jar(ID, game, id))
            .checksum(Checksum::Md5(build.md5));
        self.host.launch_jar(setup, job).await
    }
}
