use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use common::download::{Checksum, Job};
use serde::Deserialize;

use super::host::bukkit_profile;
use super::{JvmHost, Startup};
use crate::core::cache::FetchError;
use crate::loader::GameVersion;
use crate::server::provider::{
    JavaVersions, Launch, Recognised, ServerProvider, Setup, SoftwareProfile, SoftwareVersion,
};
use crate::server::{Sample, ServerError};

const API_URL: &str = "https://fill.papermc.io/v3/projects";
const DOWNLOAD: &str = "server:default";
const STABLE: &[&str] = &["STABLE", "RECOMMENDED"];
const LISTING_TTL: Duration = Duration::from_secs(10 * 60);

pub(super) struct Paper {
    profile: SoftwareProfile,
    startup: Startup,
    host: Arc<JvmHost>,
}

#[derive(Deserialize)]
struct Listing {
    versions: HashMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct Build {
    id: u32,
    channel: String,
    downloads: HashMap<String, Download>,
}

#[derive(Deserialize)]
struct Download {
    checksums: Checksums,
    size: u64,
    url: String,
}

#[derive(Deserialize)]
struct Checksums {
    sha256: String,
}

impl Paper {
    pub(super) fn new(
        id: &'static str,
        name: &'static str,
        loaders: &'static [&'static str],
        startup: Startup,
        host: Arc<JvmHost>,
    ) -> Self {
        Self {
            profile: bukkit_profile(id, name, loaders),
            startup,
            host,
        }
    }
}

#[async_trait]
impl ServerProvider for Paper {
    fn profile(&self) -> &SoftwareProfile {
        &self.profile
    }

    fn recognise(&self, sample: &Sample) -> Option<Recognised> {
        self.startup.recognise(sample)
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        let project = self.profile.id;
        let listing: Listing = self
            .host
            .cache
            .json(
                &format!("{API_URL}/{project}"),
                &format!("{project}/versions.json"),
                Some(LISTING_TTL),
            )
            .await?;
        let supported = listing.versions.into_values().flatten().collect();
        self.host.supported(&supported).await
    }

    async fn default_properties(
        &self,
        game: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, ServerError> {
        self.host.default_properties(game).await
    }

    async fn java_versions(&self, game: &str) -> Result<Option<JavaVersions>, ServerError> {
        self.host.java_versions(game).await.map(Some)
    }

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.host.game(game).await?;
        let project = self.profile.id;
        let builds: Result<Vec<Build>, _> = self
            .host
            .cache
            .json(
                &format!("{API_URL}/{project}/versions/{game}/builds"),
                &format!("{project}/{game}.json"),
                Some(LISTING_TTL),
            )
            .await;
        let builds = match builds {
            Err(FetchError::Service { status: 404, .. }) => Vec::new(),
            builds => builds?,
        };
        if builds.is_empty() {
            return Err(ServerError::no_server(project, game));
        }
        Ok(builds
            .into_iter()
            .map(|build| SoftwareVersion {
                id: build.id.to_string(),
                stable: STABLE.contains(&build.channel.as_str()),
            })
            .collect())
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let (project, game) = (self.profile.id, setup.game_version);
        let id = setup.required_version(project)?;
        let mut build: Build = self
            .host
            .cache
            .json(
                &format!("{API_URL}/{project}/versions/{game}/builds/{id}"),
                &format!("{project}/{game}/{id}.json"),
                None,
            )
            .await?;
        let download = build
            .downloads
            .remove(DOWNLOAD)
            .ok_or_else(|| ServerError::no_server(project, game))?;
        let jar = self.host.build_jar(project, game, id);
        let job = Job::new(download.url, jar)
            .size(download.size)
            .checksum(Checksum::Sha256(download.checksums.sha256));
        self.host.launch_jar(setup, job).await
    }
}
