use crate::loader::{
    GameSupport, Loader, LoaderContext, LoaderError, LoaderKind, LoaderVersion, VersionPatch,
};

pub(in crate::loader) struct Vanilla;

impl Loader for Vanilla {
    const KIND: LoaderKind = LoaderKind::Vanilla;

    fn new(_context: LoaderContext) -> Self {
        Self
    }

    async fn games(&self) -> Result<GameSupport, LoaderError> {
        Ok(GameSupport::Any)
    }

    async fn versions(&self, _game: &str) -> Result<Vec<LoaderVersion>, LoaderError> {
        Ok(Vec::new())
    }

    async fn patch(
        &self,
        _game: &str,
        _version: &str,
    ) -> Result<Option<VersionPatch>, LoaderError> {
        Ok(None)
    }
}
