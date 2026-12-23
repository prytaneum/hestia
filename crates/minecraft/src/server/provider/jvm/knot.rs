use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;

use super::host::{COMMANDS, MODS, PORTS, text};
use super::{JvmHost, Program};
use crate::content::compatible;
use crate::core::host::Host;
use crate::game::{Environment, Features, Library};
use crate::install::fetch_libraries;
use crate::java::JavaError;
use crate::launch::client::classpath;
use crate::loader::{GameVersion, LoaderKind};
use crate::server::ServerError;
use crate::server::ports::PortSpec;
use crate::server::provider::{
    Commands, ContentSupport, Launch, ServerProvider, Setup, SoftwareVersion,
};

pub(super) struct Knot {
    kind: LoaderKind,
    name: &'static str,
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
            name,
            meta_url,
            host,
        }
    }
}

#[async_trait]
impl ServerProvider for Knot {
    fn id(&self) -> &'static str {
        self.kind.into()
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
            kinds: MODS,
            loaders: compatible(self.kind),
        }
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

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.host.loader_versions(self.kind, game).await
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let host = &self.host;
        let version = setup.required_version(self.id())?;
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
