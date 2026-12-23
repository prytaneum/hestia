use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use common::download::{Checksum, Job};
use serde::Deserialize;

use super::JvmHost;
use super::host::{COMMANDS, PLUGINS, PORTS};
use crate::core::cache::FetchError;
use crate::loader::GameVersion;
use crate::server::ServerError;
use crate::server::ports::PortSpec;
use crate::server::provider::{
    Commands, ContentSupport, Launch, ServerProvider, Setup, SoftwareVersion,
};

const API_URL: &str = "https://fill.papermc.io/v3/projects";
const DOWNLOAD: &str = "server:default";
const STABLE: &[&str] = &["STABLE", "RECOMMENDED"];
const LISTING_TTL: Duration = Duration::from_secs(10 * 60);

pub(super) struct Paper {
    project: &'static str,
    name: &'static str,
    loaders: &'static [&'static str],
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
        project: &'static str,
        name: &'static str,
        loaders: &'static [&'static str],
        host: Arc<JvmHost>,
    ) -> Self {
        Self {
            project,
            name,
            loaders,
            host,
        }
    }
}

#[async_trait]
impl ServerProvider for Paper {
    fn id(&self) -> &'static str {
        self.project
    }

    fn name(&self) -> &str {
        self.name
    }

    fn ports(&self) -> &'static [PortSpec] {
        PORTS
    }

    fn commands(&self) -> &'static Commands {
        &COMMANDS
    }

    fn content(&self) -> ContentSupport {
        ContentSupport {
            kinds: PLUGINS,
            loaders: self.loaders,
        }
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        let project = self.project;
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

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.host.game(game).await?;
        let project = self.project;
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
        let (project, game) = (self.project, setup.game_version);
        let id = setup.required_version(self.id())?;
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
