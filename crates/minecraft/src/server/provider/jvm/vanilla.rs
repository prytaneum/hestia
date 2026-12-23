use std::sync::Arc;

use async_trait::async_trait;

use super::host::{COMMANDS, PORTS, text};
use super::{JvmHost, Program};
use crate::content::ContentKind;
use crate::game::Side;
use crate::loader::{GameVersion, LoaderKind};
use crate::server::ServerError;
use crate::server::ports::PortSpec;
use crate::server::provider::{
    Commands, ContentSupport, Launch, ServerProvider, Setup, SoftwareVersion,
};

pub(super) struct Vanilla {
    host: Arc<JvmHost>,
}

impl Vanilla {
    pub(super) fn new(host: Arc<JvmHost>) -> Self {
        Self { host }
    }
}

#[async_trait]
impl ServerProvider for Vanilla {
    fn id(&self) -> &'static str {
        LoaderKind::Vanilla.into()
    }

    fn name(&self) -> &str {
        "Vanilla"
    }

    fn ports(&self) -> &'static [PortSpec] {
        PORTS
    }

    fn commands(&self) -> &'static Commands {
        &COMMANDS
    }

    fn content(&self) -> ContentSupport {
        ContentSupport {
            kinds: &[ContentKind::DataPack],
            loaders: &[],
        }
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
