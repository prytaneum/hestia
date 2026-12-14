use std::future::Future;
use std::pin::Pin;

use super::LoaderKind;
use super::patch::VersionPatch;
use super::version_loader::Loader;
use crate::instance::{InstanceError, LoaderVersion};

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub(super) trait ErasedLoader: Send + Sync {
    fn kind(&self) -> LoaderKind;

    fn versions<'a>(
        &'a self,
        game: &'a str,
    ) -> BoxFuture<'a, Result<Vec<LoaderVersion>, InstanceError>>;

    fn patch<'a>(
        &'a self,
        game: &'a str,
        version: &'a str,
    ) -> BoxFuture<'a, Result<Option<VersionPatch>, InstanceError>>;
}

impl<L: Loader> ErasedLoader for L {
    fn kind(&self) -> LoaderKind {
        L::KIND
    }

    fn versions<'a>(
        &'a self,
        game: &'a str,
    ) -> BoxFuture<'a, Result<Vec<LoaderVersion>, InstanceError>> {
        Box::pin(Loader::versions(self, game))
    }

    fn patch<'a>(
        &'a self,
        game: &'a str,
        version: &'a str,
    ) -> BoxFuture<'a, Result<Option<VersionPatch>, InstanceError>> {
        Box::pin(Loader::patch(self, game, version))
    }
}
