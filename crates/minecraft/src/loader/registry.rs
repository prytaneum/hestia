use chrono::{DateTime, Utc};
use common::http::Client;

use super::modded::Modded;
use super::vanilla::{Catalog, GameVersion, Vanilla};
use super::{GameSupport, Loader, LoaderError, LoaderInfo, LoaderKind, LoaderVersion};
use crate::content::ContentKind;
use crate::core::cache::Cache;
use crate::game::{GamePaths, Library, QuickPlaySupport};

pub struct Loaders {
    pub(super) paths: GamePaths,
    pub(super) catalog: Catalog,
    registered: Vec<Box<dyn Loader>>,
}

impl Loaders {
    pub fn new(http: Client, paths: GamePaths) -> Self {
        let cache = Cache::new(paths.cache.clone(), http);
        let modded = cache.join("loaders");
        let registered: Vec<Box<dyn Loader>> = vec![
            Box::new(Vanilla),
            Box::new(Modded::new(
                LoaderKind::Fabric,
                "Fabric",
                "fabric/v0",
                &["fabric.mod.json"],
                "fabric-loader-{version}-{game}",
                &modded,
            )),
            Box::new(Modded::new(
                LoaderKind::Quilt,
                "Quilt",
                "quilt/v1",
                &["quilt.mod.json"],
                "quilt-loader-{version}-{game}",
                &modded,
            )),
            Box::new(Modded::new(
                LoaderKind::Forge,
                "Forge",
                "forge/v0",
                &["META-INF/mods.toml", "mcmod.info"],
                "{game}-forge-{version}",
                &modded,
            )),
            Box::new(Modded::new(
                LoaderKind::NeoForge,
                "NeoForge",
                "neo/v0",
                &["META-INF/neoforge.mods.toml"],
                "neoforge-{version}",
                &modded,
            )),
        ];
        tracing::info!(root = %paths.versions.display(), "loaders ready");
        Self {
            catalog: Catalog::new(cache.join("mojang")),
            registered,
            paths,
        }
    }

    pub fn info(&self) -> Vec<LoaderInfo> {
        self.registered
            .iter()
            .map(|loader| LoaderInfo {
                id: loader.kind(),
                name: loader.name(),
                has_versions: loader.versioned(),
            })
            .collect()
    }

    pub fn content(&self, kind: LoaderKind) -> Result<&'static [ContentKind], LoaderError> {
        Ok(self.get(kind)?.content())
    }

    pub fn mod_manifests(&self) -> Vec<&'static str> {
        self.registered
            .iter()
            .flat_map(|loader| loader.mod_manifests().iter().copied())
            .collect()
    }

    pub(crate) fn installed(&self, id: &str, game: &str) -> Option<(LoaderKind, String)> {
        self.registered.iter().find_map(|loader| {
            let pattern = loader.installed_as()?.replace("{game}", game);
            let (before, after) = pattern.split_once("{version}")?;
            let version = id.strip_prefix(before)?.strip_suffix(after)?;
            (!version.is_empty()).then(|| (loader.kind(), version.to_owned()))
        })
    }

    pub async fn game_versions(&self, kind: LoaderKind) -> Result<Vec<GameVersion>, LoaderError> {
        let support = self.games(kind).await?;
        let mut versions = self.catalog.list().await?;
        versions.retain(|version| support.allows(&version.id));
        Ok(versions)
    }

    pub async fn released(&self, game: &str) -> Result<DateTime<Utc>, LoaderError> {
        Ok(self.catalog.find(game).await?.release_time)
    }

    pub async fn quick_play(&self, game: &str) -> Result<QuickPlaySupport, LoaderError> {
        let entry = self.catalog.find(game).await?;
        Ok(self.catalog.info(&entry).await?.quick_play().into())
    }

    pub async fn versions(
        &self,
        kind: LoaderKind,
        game: &str,
    ) -> Result<Vec<LoaderVersion>, LoaderError> {
        self.get(kind)?.versions(game).await
    }

    pub(crate) async fn libraries(
        &self,
        kind: LoaderKind,
        game: &str,
        version: &str,
    ) -> Result<Vec<Library>, LoaderError> {
        Ok(self
            .get(kind)?
            .patch(game, version)
            .await?
            .map(|patch| patch.libraries)
            .unwrap_or_default())
    }

    pub(super) async fn games(&self, kind: LoaderKind) -> Result<GameSupport, LoaderError> {
        self.get(kind)?.games().await
    }

    pub(super) fn get(&self, kind: LoaderKind) -> Result<&dyn Loader, LoaderError> {
        self.registered
            .iter()
            .find(|loader| loader.kind() == kind)
            .map(AsRef::as_ref)
            .ok_or(LoaderError::NotFound(kind))
    }
}
