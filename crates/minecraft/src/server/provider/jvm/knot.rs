use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;

use super::host::{MODS, profile, text};
use super::{JvmHost, Program, Startup};
use crate::content::compatible;
use crate::core::host::Host;
use crate::game::{Environment, Features, Library};
use crate::install::fetch_libraries;
use crate::java::JavaError;
use crate::launch::client::classpath;
use crate::loader::{GameVersion, LoaderKind};
use crate::server::provider::{
    JavaVersions, Launch, Recognised, ServerProvider, Setup, SoftwareProfile, SoftwareVersion,
};
use crate::server::{Sample, ServerError};

pub(super) struct Knot {
    kind: LoaderKind,
    profile: SoftwareProfile,
    startup: Startup,
    meta_url: &'static str,
    host: Arc<JvmHost>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    main_class: String,
    libraries: Vec<Library>,
}

impl Knot {
    pub(super) fn new(
        kind: LoaderKind,
        name: &'static str,
        meta_url: &'static str,
        host: Arc<JvmHost>,
    ) -> Self {
        Self {
            kind,
            profile: profile(kind.into(), name, MODS, compatible(kind)),
            startup: Startup::exact(&format!(
                r"Loading Minecraft (?<game>\S+) with {name} Loader (?<version>\S+)"
            )),
            meta_url,
            host,
        }
    }
}

#[async_trait]
impl ServerProvider for Knot {
    fn profile(&self) -> &SoftwareProfile {
        &self.profile
    }

    fn recognise(&self, sample: &Sample) -> Option<Recognised> {
        self.startup.recognise(sample)
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        self.host.game_versions(self.kind).await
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
        self.host.loader_versions(self.kind, game).await
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let host = &self.host;
        let version = setup.required_version(self.profile.id)?;
        let game = host.game(setup.game_version).await?;
        let profile: Profile = host
            .cache
            .json(
                &format!(
                    "{}/versions/loader/{}/{version}/server/json",
                    self.meta_url, game.game
                ),
                &format!("{}/{}/{version}.json", self.kind, game.game),
                None,
            )
            .await?;
        let runtime = host.runtime(&game, setup).await?;
        let os = Host::current().ok_or(JavaError::UnsupportedPlatform)?.os;
        let environment = Environment {
            os,
            arch: runtime.arch,
            features: Features::default(),
        };
        let paths = &host.toolkit.paths;
        fetch_libraries(
            &profile.libraries,
            &paths.libraries,
            &environment,
            &host.toolkit.downloader,
            |progress| setup.downloading(progress),
        )
        .await?;
        let jar = host.game_jar(setup, &game).await?;
        let classpath = classpath(&profile.libraries, &paths.libraries, &environment, jar)?
            .iter()
            .map(|path| text(path))
            .collect::<Vec<_>>()
            .join(os.classpath_separator());
        let program = Program {
            entry: vec!["-cp".to_owned(), classpath, profile.main_class],
            read_only: vec![paths.libraries.clone(), paths.version_dir(&game.game)],
        };
        host.launch(setup, &game, &runtime, program).await
    }
}
