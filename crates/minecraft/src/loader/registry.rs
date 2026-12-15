use common::http::Client;

use super::modded::{Fabric, Forge, Modded, NeoForge, Quilt};
use super::vanilla::{Catalog, GameVersion, Vanilla};
use super::{
    ErasedLoader, GameSupport, Loader, LoaderContext, LoaderError, LoaderKind, LoaderVersion,
};
use crate::core::cache::Cache;
use crate::game::GamePaths;

pub struct Loaders {
    pub(super) paths: GamePaths,
    pub(super) catalog: Catalog,
    context: LoaderContext,
    registered: Vec<Box<dyn ErasedLoader>>,
}

impl Loaders {
    pub fn new(http: Client, paths: GamePaths) -> Self {
        let cache = Cache::new(paths.cache.clone(), http);
        let mut loaders = Self {
            catalog: Catalog::new(cache.join("mojang")),
            context: LoaderContext {
                cache: cache.join("loaders"),
            },
            registered: Vec::new(),
            paths,
        };
        loaders.register::<Vanilla>();
        loaders.register::<Modded<Fabric>>();
        loaders.register::<Modded<Quilt>>();
        loaders.register::<Modded<Forge>>();
        loaders.register::<Modded<NeoForge>>();
        tracing::info!(root = %loaders.paths.versions.display(), "loaders ready");
        loaders
    }

    pub fn kinds(&self) -> Vec<LoaderKind> {
        self.registered.iter().map(|loader| loader.kind()).collect()
    }

    pub async fn game_versions(&self, kind: LoaderKind) -> Result<Vec<GameVersion>, LoaderError> {
        let support = self.games(kind).await?;
        let mut versions = self.catalog.list().await?;
        versions.retain(|version| support.allows(&version.id));
        Ok(versions)
    }

    pub async fn versions(
        &self,
        kind: LoaderKind,
        game: &str,
    ) -> Result<Vec<LoaderVersion>, LoaderError> {
        self.get(kind)?.versions(game).await
    }

    pub(super) async fn games(&self, kind: LoaderKind) -> Result<GameSupport, LoaderError> {
        self.get(kind)?.games().await
    }

    pub(super) fn get(&self, kind: LoaderKind) -> Result<&dyn ErasedLoader, LoaderError> {
        self.registered
            .iter()
            .find(|loader| loader.kind() == kind)
            .map(AsRef::as_ref)
            .ok_or(LoaderError::NotFound(kind))
    }

    fn register<L: Loader>(&mut self) {
        self.registered.push(Box::new(L::new(self.context.clone())));
        tracing::debug!(kind = %L::KIND, "loader registered");
    }
}
