use super::erased::ErasedLoader;
use super::patch::VersionPatch;
use super::vanilla::Vanilla;
use super::version_loader::Loader;
use super::{LoaderContext, LoaderKind};
use crate::instance::{InstanceError, LoaderVersion};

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
    ) -> Result<Vec<LoaderVersion>, InstanceError> {
        self.get(kind)?.versions(game).await
    }

    pub(crate) async fn patch(
        &self,
        kind: LoaderKind,
        game: &str,
        version: &str,
    ) -> Result<Option<VersionPatch>, InstanceError> {
        self.get(kind)?.patch(game, version).await
    }

    fn register<L: Loader>(&mut self) {
        self.registered.push(Box::new(L::new(self.context.clone())));
        tracing::debug!(kind = %L::KIND, "loader registered");
    }

    fn get(&self, kind: LoaderKind) -> Result<&dyn ErasedLoader, InstanceError> {
        self.registered
            .iter()
            .find(|loader| loader.kind() == kind)
            .map(AsRef::as_ref)
            .ok_or(InstanceError::LoaderNotFound(kind))
    }
}
