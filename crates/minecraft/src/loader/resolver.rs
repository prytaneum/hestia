use super::{LoaderError, LoaderKind, LoaderVersion, Loaders, merge};
use crate::core::fs;
use crate::game::{GamePaths, ResolvedVersion, VersionInfo};

impl Loaders {
    pub(crate) async fn validate(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<String>,
    ) -> Result<Option<String>, LoaderError> {
        self.catalog.find(game).await?;
        let loader_version = match loader {
            LoaderKind::Vanilla => None,
            _ => Some(self.choose(loader, game, loader_version).await?),
        };
        let id = compose_id(game, loader, loader_version.as_deref());
        if !fs::is_single(&id) {
            return Err(LoaderError::VersionNotFound {
                loader,
                version: loader_version.unwrap_or_default(),
                game: game.to_owned(),
            });
        }
        Ok(loader_version)
    }

    #[tracing::instrument(skip(self))]
    pub(crate) async fn resolve(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<&str>,
    ) -> Result<ResolvedVersion, LoaderError> {
        let entry = self.catalog.find(game).await?;
        let mut info = self.catalog.info(&entry).await?;
        if let Some(patch) = self
            .get(loader)?
            .patch(game, loader_version.unwrap_or_default())
            .await?
        {
            info = merge(info, patch);
        }
        let id = compose_id(game, loader, loader_version);
        if !fs::is_single(&id) {
            return Err(LoaderError::UnsafePath(id));
        }
        info.id.clone_from(&id);
        write_resolved(&self.paths, &id, &info).await?;
        Ok(ResolvedVersion {
            id,
            game: game.to_owned(),
            info,
        })
    }

    async fn choose(
        &self,
        loader: LoaderKind,
        game: &str,
        requested: Option<String>,
    ) -> Result<String, LoaderError> {
        let unsupported = || LoaderError::Unsupported {
            loader,
            game: game.to_owned(),
        };
        if !self.games(loader).await?.allows(game) {
            return Err(unsupported());
        }
        let available = self.versions(loader, game).await?;
        match requested {
            Some(version) if available.iter().any(|candidate| candidate.id == version) => {
                Ok(version)
            }
            Some(version) => Err(LoaderError::VersionNotFound {
                loader,
                version,
                game: game.to_owned(),
            }),
            None => recommended(&available)
                .map(|candidate| candidate.id.clone())
                .ok_or_else(unsupported),
        }
    }
}

fn recommended(available: &[LoaderVersion]) -> Option<&LoaderVersion> {
    available
        .iter()
        .find(|candidate| candidate.stable)
        .or_else(|| available.first())
}

fn compose_id(game: &str, loader: LoaderKind, version: Option<&str>) -> String {
    match (loader, version) {
        (LoaderKind::Vanilla, _) | (_, None) => game.to_owned(),
        (loader, Some(version)) => format!("{game}-{loader}-{version}"),
    }
}

async fn write_resolved(
    paths: &GamePaths,
    id: &str,
    info: &VersionInfo,
) -> Result<(), LoaderError> {
    let path = paths.version_file(id, "json");
    fs::write_json(&path, info)
        .await
        .map_err(LoaderError::io(&path))
}
