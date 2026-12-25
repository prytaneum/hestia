use std::path::Path;
use std::sync::Arc;

use async_trait::async_trait;

use super::host::{bukkit_profile, text};
use super::{BuildTools, Program, Startup};
use crate::loader::GameVersion;
use crate::server::provider::{
    JavaVersions, Launch, Recognised, ServerProvider, Setup, SoftwareProfile, SoftwareVersion,
};
use crate::server::{Sample, ServerError};

const SKIP_AGE_CHECK: &str = "-DIReallyKnowWhatIAmDoingISwear=true";

pub(super) struct Spigot {
    profile: SoftwareProfile,
    startup: Startup,
    tools: Arc<BuildTools>,
}

impl Spigot {
    pub(super) fn new(
        id: &'static str,
        name: &'static str,
        loaders: &'static [&'static str],
        startup: Startup,
        tools: Arc<BuildTools>,
    ) -> Self {
        Self {
            profile: bukkit_profile(id, name, loaders),
            startup,
            tools,
        }
    }
}

#[async_trait]
impl ServerProvider for Spigot {
    fn profile(&self) -> &SoftwareProfile {
        &self.profile
    }

    fn recognise(&self, sample: &Sample) -> Option<Recognised> {
        self.startup.recognise(sample)
    }

    async fn game_versions(&self) -> Result<Vec<GameVersion>, ServerError> {
        let revisions = self.tools.revisions().await?;
        self.tools.host.supported(&revisions).await
    }

    async fn default_properties(
        &self,
        game: &str,
    ) -> Result<Vec<(&'static str, &'static str)>, ServerError> {
        self.tools.host.default_properties(game).await
    }

    async fn java_versions(&self, game: &str) -> Result<Option<JavaVersions>, ServerError> {
        self.tools.host.java_versions(game).await.map(Some)
    }

    async fn versions(&self, game: &str) -> Result<Vec<SoftwareVersion>, ServerError> {
        self.tools.host.game(game).await?;
        let revision = self
            .tools
            .revision(game)
            .await?
            .ok_or_else(|| ServerError::no_server(self.profile.id, game))?;
        Ok(vec![SoftwareVersion {
            id: revision.name,
            stable: true,
        }])
    }

    async fn prepare(&self, setup: &Setup<'_>) -> Result<Launch, ServerError> {
        let id = setup.required_version(self.profile.id)?;
        let jar = self.tools.ensure(setup, self.profile.id, id).await?;
        let host = &self.tools.host;
        let game = host.game(setup.game_version).await?;
        let runtime = host.runtime(&game, setup).await?;
        let program = Program {
            entry: vec![SKIP_AGE_CHECK.to_owned(), "-jar".to_owned(), text(&jar)],
            read_only: jar.parent().map(Path::to_path_buf).into_iter().collect(),
        };
        host.launch(setup, &game, &runtime, program).await
    }
}
