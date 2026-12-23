use std::time::Duration;

use async_trait::async_trait;

use super::{Manifest, Profile};
use crate::content::ContentKind;
use crate::core::cache::Cache;
use crate::core::fs;
use crate::loader::{GameSupport, Loader, LoaderError, LoaderKind, LoaderVersion, VersionPatch};

const META_URL: &str = "https://launcher-meta.modrinth.com";
const MANIFEST_FILE: &str = "manifest.json";
const MANIFEST_TTL: Duration = Duration::from_secs(10 * 60);
const PRERELEASE: char = '-';

pub(in crate::loader) struct Modded {
    kind: LoaderKind,
    name: &'static str,
    path: &'static str,
    mod_manifests: &'static [&'static str],
    installed_as: &'static str,
    cache: Cache,
}

impl Modded {
    pub(in crate::loader) fn new(
        kind: LoaderKind,
        name: &'static str,
        path: &'static str,
        mod_manifests: &'static [&'static str],
        installed_as: &'static str,
        cache: &Cache,
    ) -> Self {
        Self {
            kind,
            name,
            path,
            mod_manifests,
            installed_as,
            cache: cache.join(<&str>::from(kind)),
        }
    }

    async fn manifest(&self, ttl: Duration) -> Result<Manifest, LoaderError> {
        let url = format!("{META_URL}/{}/{MANIFEST_FILE}", self.path);
        Ok(self.cache.json(&url, MANIFEST_FILE, Some(ttl)).await?)
    }

    async fn profile(&self, game: &str, version: &str) -> Result<Profile, LoaderError> {
        let missing = || LoaderError::VersionNotFound {
            loader: self.kind,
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

#[async_trait]
impl Loader for Modded {
    fn kind(&self) -> LoaderKind {
        self.kind
    }

    fn name(&self) -> &'static str {
        self.name
    }

    fn versioned(&self) -> bool {
        true
    }

    fn content(&self) -> &'static [ContentKind] {
        &[
            ContentKind::Mod,
            ContentKind::ResourcePack,
            ContentKind::ShaderPack,
            ContentKind::DataPack,
            ContentKind::World,
        ]
    }

    fn mod_manifests(&self) -> &'static [&'static str] {
        self.mod_manifests
    }

    fn installed_as(&self) -> Option<&'static str> {
        Some(self.installed_as)
    }

    async fn games(&self) -> Result<GameSupport, LoaderError> {
        Ok(GameSupport::Only(
            self.manifest(MANIFEST_TTL).await?.games(),
        ))
    }

    async fn versions(&self, game: &str) -> Result<Vec<LoaderVersion>, LoaderError> {
        let manifest = self.manifest(MANIFEST_TTL).await?;
        let entries = manifest.loaders(game);
        let flagged = entries.iter().any(|entry| entry.stable);
        Ok(entries
            .iter()
            .map(|entry| LoaderVersion {
                id: entry.id.clone(),
                stable: if flagged {
                    entry.stable
                } else {
                    !entry.id.contains(PRERELEASE)
                },
            })
            .collect())
    }

    async fn patch(&self, game: &str, version: &str) -> Result<Option<VersionPatch>, LoaderError> {
        Ok(Some(self.profile(game, version).await?.into_patch(game)))
    }
}
