use std::marker::PhantomData;
use std::time::Duration;

use super::flavor::Flavor;
use super::manifest::Manifest;
use super::profile::Profile;
use crate::core::cache::Cache;
use crate::core::fs;
use crate::game::loader::{
    GameSupport, Loader, LoaderContext, LoaderError, LoaderKind, LoaderVersion, VersionPatch,
};

const META_URL: &str = "https://launcher-meta.modrinth.com";
const MANIFEST_FILE: &str = "manifest.json";
const MANIFEST_TTL: Duration = Duration::from_secs(10 * 60);

pub(in crate::game::loader) struct Modded<F> {
    cache: Cache,
    flavor: PhantomData<F>,
}

impl<F: Flavor> Modded<F> {
    async fn manifest(&self, ttl: Duration) -> Result<Manifest, LoaderError> {
        let url = format!("{META_URL}/{}/{MANIFEST_FILE}", F::PATH);
        Ok(self.cache.json(&url, MANIFEST_FILE, Some(ttl)).await?)
    }

    async fn profile(&self, game: &str, version: &str) -> Result<Profile, LoaderError> {
        let missing = || LoaderError::VersionNotFound {
            loader: F::KIND,
            version: version.to_owned(),
            game: game.to_owned(),
        };
        let entry = match self.manifest(MANIFEST_TTL).await?.find(game, version) {
            Some(entry) => entry.clone(),
            None => {
                tracing::debug!(game, version, "loader version missing from cached manifest");
                self.manifest(Duration::ZERO)
                    .await?
                    .find(game, version)
                    .cloned()
                    .ok_or_else(missing)?
            }
        };
        if !fs::is_single(game) || !fs::is_single(&entry.id) {
            return Err(LoaderError::UnsafePath(format!("{game}/{}", entry.id)));
        }
        let name = format!("profiles/{game}/{}.json", entry.id);
        Ok(self.cache.json(&entry.url, &name, None).await?)
    }
}

impl<F: Flavor> Loader for Modded<F> {
    const KIND: LoaderKind = F::KIND;

    fn new(context: LoaderContext) -> Self {
        Self {
            cache: context.cache.join(<&str>::from(F::KIND)),
            flavor: PhantomData,
        }
    }

    async fn games(&self) -> Result<GameSupport, LoaderError> {
        Ok(GameSupport::Only(
            self.manifest(MANIFEST_TTL).await?.games(),
        ))
    }

    async fn versions(&self, game: &str) -> Result<Vec<LoaderVersion>, LoaderError> {
        Ok(self
            .manifest(MANIFEST_TTL)
            .await?
            .loaders(game)
            .iter()
            .map(|entry| LoaderVersion {
                id: entry.id.clone(),
                stable: entry.stable,
            })
            .collect())
    }

    async fn patch(&self, game: &str, version: &str) -> Result<Option<VersionPatch>, LoaderError> {
        Ok(Some(self.profile(game, version).await?.into_patch(game)))
    }
}
