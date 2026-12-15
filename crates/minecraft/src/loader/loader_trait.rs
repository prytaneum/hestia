use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;

use serde::Serialize;

use super::{LoaderError, LoaderKind, VersionPatch};
use crate::core::cache::Cache;

pub(super) trait Loader: Send + Sync + 'static {
    const KIND: LoaderKind;

    fn new(context: LoaderContext) -> Self;

    fn games(&self) -> impl Future<Output = Result<GameSupport, LoaderError>> + Send;

    fn versions(
        &self,
        game: &str,
    ) -> impl Future<Output = Result<Vec<LoaderVersion>, LoaderError>> + Send;

    fn patch(
        &self,
        game: &str,
        version: &str,
    ) -> impl Future<Output = Result<Option<VersionPatch>, LoaderError>> + Send;
}

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub(super) trait ErasedLoader: Send + Sync {
    fn kind(&self) -> LoaderKind;

    fn games(&self) -> BoxFuture<'_, Result<GameSupport, LoaderError>>;

    fn versions<'a>(
        &'a self,
        game: &'a str,
    ) -> BoxFuture<'a, Result<Vec<LoaderVersion>, LoaderError>>;

    fn patch<'a>(
        &'a self,
        game: &'a str,
        version: &'a str,
    ) -> BoxFuture<'a, Result<Option<VersionPatch>, LoaderError>>;
}

impl<L: Loader> ErasedLoader for L {
    fn kind(&self) -> LoaderKind {
        L::KIND
    }

    fn games(&self) -> BoxFuture<'_, Result<GameSupport, LoaderError>> {
        Box::pin(Loader::games(self))
    }

    fn versions<'a>(
        &'a self,
        game: &'a str,
    ) -> BoxFuture<'a, Result<Vec<LoaderVersion>, LoaderError>> {
        Box::pin(Loader::versions(self, game))
    }

    fn patch<'a>(
        &'a self,
        game: &'a str,
        version: &'a str,
    ) -> BoxFuture<'a, Result<Option<VersionPatch>, LoaderError>> {
        Box::pin(Loader::patch(self, game, version))
    }
}

#[derive(Clone)]
pub(super) struct LoaderContext {
    pub cache: Cache,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoaderVersion {
    pub id: String,
    pub stable: bool,
}

pub(super) enum GameSupport {
    Any,
    Only(HashSet<String>),
}

impl GameSupport {
    pub(super) fn allows(&self, game: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Only(games) => games.contains(game),
        }
    }
}
