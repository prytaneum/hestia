use std::sync::Arc;

use async_trait::async_trait;

use super::host::{profile, text};
use super::{JvmHost, Program, Startup};
use crate::content::ContentKind;
use crate::game::Side;
use crate::loader::{GameVersion, LoaderKind};
use crate::server::provider::{
    JavaVersions, Launch, Recognised, ServerProvider, Setup, SoftwareProfile, SoftwareVersion,
};
use crate::server::{Sample, ServerError};

pub(super) struct Vanilla {
    profile: SoftwareProfile,
    startup: Startup,
    host: Arc<JvmHost>,
}

impl Vanilla {
    pub(super) fn new(host: Arc<JvmHost>) -> Self {
        let kinds = &[ContentKind::DataPack];
        Self {
            profile: profile(LoaderKind::Vanilla.into(), "Vanilla", kinds, &[]),
            startup: Startup::vanilla(),
            host,
        }
    }
}

#[async_trait]
impl ServerProvider for Vanilla {
    fn profile(&self) -> &SoftwareProfile {
        &self.profile
    }

    fn recognise(&self, sample: &Sample) -> Option<Recognised> {
        self.startup.recognise(sample)
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        self.host.game_versions(LoaderKind::Vanilla).await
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
        match self.host.game(game).await?.info.download(Side::Server) {
            Some(_) => Ok(Vec::new()),
            None => Err(ServerError::no_server(LoaderKind::Vanilla, game)),
        }
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let game = self.host.game(setup.game_version).await?;
        let jar = self.host.game_jar(setup, &game).await?;
        let runtime = self.host.runtime(&game, setup).await?;
        let program = Program {
            entry: vec!["-jar".to_owned(), text(&jar)],
            read_only: vec![self.host.toolkit.paths.version_dir(&game.game)],
        };
        self.host.launch(setup, &game, &runtime, program).await
    }
}
