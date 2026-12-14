use super::vanilla::Vanilla;
use super::{ErasedLoader, Loader, LoaderContext, LoaderError, LoaderKind, LoaderVersion, merge};
use crate::core::fs;
use crate::game::{GamePaths, ResolvedVersion, VersionInfo, Versions};

pub(crate) struct Loaders {
    context: LoaderContext,
    registered: Vec<Box<dyn ErasedLoader>>,
}

impl Loaders {
    pub(crate) fn new(context: LoaderContext) -> Self {
        let mut loaders = Self {
            context,
            registered: Vec::new(),
        };
        loaders.register::<Vanilla>();
        loaders
    }

    pub(crate) fn kinds(&self) -> Vec<LoaderKind> {
        self.registered.iter().map(|loader| loader.kind()).collect()
    }

    pub(crate) async fn versions(
        &self,
        kind: LoaderKind,
        game: &str,
    ) -> Result<Vec<LoaderVersion>, LoaderError> {
        self.get(kind)?.versions(game).await
    }

    pub(crate) async fn validate(
        &self,
        versions: &Versions,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<String>,
    ) -> Result<Option<String>, LoaderError> {
        versions.find(game).await?;
        let loader_version = match loader {
            LoaderKind::Vanilla => {
                self.versions(loader, game).await?;
                None
            }
            _ => {
                let version = loader_version.ok_or_else(|| LoaderError::VersionNotFound {
                    loader,
                    version: String::new(),
                    game: game.to_owned(),
                })?;
                let available = self.versions(loader, game).await?;
                if !available.iter().any(|candidate| candidate.id == version) {
                    return Err(LoaderError::VersionNotFound {
                        loader,
                        version,
                        game: game.to_owned(),
                    });
                }
                Some(version)
            }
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

    #[tracing::instrument(skip(self, versions, paths))]
    pub(crate) async fn resolve(
        &self,
        versions: &Versions,
        paths: &GamePaths,
        game: &str,
        loader: LoaderKind,
        loader_version: Option<&str>,
    ) -> Result<ResolvedVersion, LoaderError> {
        let entry = versions.find(game).await?;
        let mut info = versions.info(&entry).await?;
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
        write_resolved(paths, &id, &info).await?;
        Ok(ResolvedVersion {
            id,
            game: game.to_owned(),
            info,
        })
    }

    fn register<L: Loader>(&mut self) {
        self.registered.push(Box::new(L::new(self.context.clone())));
        tracing::debug!(kind = %L::KIND, "loader registered");
    }

    fn get(&self, kind: LoaderKind) -> Result<&dyn ErasedLoader, LoaderError> {
        self.registered
            .iter()
            .find(|loader| loader.kind() == kind)
            .map(AsRef::as_ref)
            .ok_or(LoaderError::NotFound(kind))
    }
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
