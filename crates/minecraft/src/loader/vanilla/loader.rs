use async_trait::async_trait;

use crate::content::ContentKind;
use crate::loader::{GameSupport, Loader, LoaderError, LoaderKind, LoaderVersion, VersionPatch};

pub(in crate::loader) struct Vanilla;

#[async_trait]
impl Loader for Vanilla {
    fn kind(&self) -> LoaderKind {
        LoaderKind::Vanilla
    }

    fn name(&self) -> &'static str {
        "Vanilla"
    }

    fn versioned(&self) -> bool {
        false
    }

    fn content(&self) -> &'static [ContentKind] {
        &[
            ContentKind::ResourcePack,
            ContentKind::DataPack,
            ContentKind::World,
        ]
    }

    fn mod_manifests(&self) -> &'static [&'static str] {
        &[]
    }

    fn installed_as(&self) -> Option<&'static str> {
        None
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
