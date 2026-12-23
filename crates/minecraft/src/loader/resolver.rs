use super::{LoaderError, LoaderKind, LoaderVersion, Loaders, merge};
use crate::core::fs;
use crate::game::{ResolvedVersion, VersionInfo};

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

    pub(crate) async fn matching(
        &self,
        loader: LoaderKind,
        game: &str,
        wanted: Option<String>,
    ) -> Result<Option<String>, LoaderError> {
        let Some(wanted) = wanted.filter(|_| loader != LoaderKind::Vanilla) else {
            return Ok(None);
        };
        let available = self.versions(loader, game).await?;
        Ok(Some(
            matching(&available, &wanted).map_or(wanted, |version| version.id.clone()),
        ))
    }

    #[tracing::instrument(skip(self))]
    pub(crate) async fn resolve(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<&str>,
    ) -> Result<ResolvedVersion, LoaderError> {
        let id = compose_id(game, loader, loader_version);
        if !fs::is_single(&id) {
            return Err(LoaderError::UnsafePath(id));
        }
        let path = self.paths.version_file(&id, "json");
        let info = match self.merged(game, loader, loader_version).await {
            Ok(mut info) => {
                info.id.clone_from(&id);
                fs::write_json(&path, &info)
                    .await
                    .map_err(LoaderError::io(&path))?;
                info
            }
            Err(error) => match fs::read_json::<VersionInfo>(&path).await {
                Some(info) => {
                    tracing::warn!(%error, "metadata unavailable, using the installed version");
                    info
                }
                None => return Err(error),
            },
        };
        Ok(ResolvedVersion {
            id,
            game: game.to_owned(),
            info,
        })
    }

    async fn merged(
        &self,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<&str>,
    ) -> Result<VersionInfo, LoaderError> {
        let entry = self.catalog.find(game).await?;
        let info = self.catalog.info(&entry).await?;
        Ok(
            match self
                .get(loader)?
                .patch(game, loader_version.unwrap_or_default())
                .await?
            {
                Some(patch) => merge(info, patch),
                None => info,
            },
        )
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

pub(crate) fn matching<'a>(
    available: &'a [LoaderVersion],
    wanted: &str,
) -> Option<&'a LoaderVersion> {
    let suffix = format!("-{wanted}");
    let infix = format!("-{wanted}-");
    available
        .iter()
        .find(|version| version.id == wanted)
        .or_else(|| {
            available
                .iter()
                .find(|version| version.id.ends_with(&suffix) || version.id.contains(&infix))
        })
}

pub(crate) fn recommended(available: &[LoaderVersion]) -> Option<&LoaderVersion> {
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

pub(crate) fn short_version<'a>(game: &str, version: &'a str) -> &'a str {
    let trimmed = version
        .strip_prefix(game)
        .and_then(|rest| rest.strip_prefix('-'))
        .unwrap_or(version);
    trimmed
        .strip_suffix(game)
        .and_then(|rest| rest.strip_suffix('-'))
        .unwrap_or(trimmed)
}
