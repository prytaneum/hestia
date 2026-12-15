use common::download::Downloader;
use common::http::Client;

use super::{
    GameError, GamePaths, GameVersion, InstallProgress, InstallTarget, InstalledVersion, Installer,
    LoaderContext, LoaderError, LoaderKind, LoaderVersion, Loaders, ResolvedVersion, Versions,
};
use crate::core::cache::Cache;

pub struct Game {
    paths: GamePaths,
    versions: Versions,
    loaders: Loaders,
    installer: Installer,
}

impl Game {
    pub fn new(http: Client, downloader: Downloader, paths: GamePaths) -> Self {
        let cache = Cache::new(paths.cache.clone(), http);
        let loaders = Loaders::new(LoaderContext {
            cache: cache.join("loaders"),
        });
        tracing::info!(root = %paths.versions.display(), "game manager ready");
        Self {
            versions: Versions::new(cache.join("mojang")),
            loaders,
            installer: Installer::new(paths.clone(), downloader),
            paths,
        }
    }

    pub async fn versions(&self, loader: LoaderKind) -> Result<Vec<GameVersion>, LoaderError> {
        let support = self.loaders.games(loader).await?;
        let mut versions = self.versions.list().await?;
        versions.retain(|version| support.allows(&version.id));
        Ok(versions)
    }

    pub fn loaders(&self) -> Vec<LoaderKind> {
        self.loaders.kinds()
    }

    pub async fn loader_versions(
        &self,
        loader: LoaderKind,
        game: &str,
    ) -> Result<Vec<LoaderVersion>, LoaderError> {
        self.loaders.versions(loader, game).await
    }

    pub(crate) fn paths(&self) -> &GamePaths {
        &self.paths
    }

    pub(crate) async fn validate(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<String>,
    ) -> Result<Option<String>, LoaderError> {
        self.loaders
            .validate(&self.versions, game, loader, loader_version)
            .await
    }

    pub(crate) async fn resolve(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<&str>,
    ) -> Result<ResolvedVersion, LoaderError> {
        self.loaders
            .resolve(&self.versions, &self.paths, game, loader, loader_version)
            .await
    }

    pub(crate) async fn install(
        &self,
        resolved: &ResolvedVersion,
        target: &InstallTarget<'_>,
        force: bool,
        on_progress: impl FnMut(InstallProgress),
    ) -> Result<InstalledVersion, GameError> {
        self.installer
            .install(resolved, target, force, on_progress)
            .await
    }
}
