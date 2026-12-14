use super::patch::VersionPatch;
use super::version_loader::Loader;
use super::{LoaderContext, LoaderKind};
use crate::instance::{InstanceError, LoaderVersion};

pub(super) struct Vanilla;

impl Loader for Vanilla {
    const KIND: LoaderKind = LoaderKind::Vanilla;

    fn new(_context: LoaderContext) -> Self {
        Self
    }

    async fn versions(&self, _game: &str) -> Result<Vec<LoaderVersion>, InstanceError> {
        Ok(Vec::new())
    }

    async fn patch(
        &self,
        _game: &str,
        _version: &str,
    ) -> Result<Option<VersionPatch>, InstanceError> {
        Ok(None)
    }
}
