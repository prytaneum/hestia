use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

use common::download::Downloader;
use common::http::Client;
use serde::Serialize;

use super::{LoaderError, LoaderKind, VersionPatch};
use crate::core::cache::Cache;

pub(crate) trait Loader: Send + Sync + 'static {
    const KIND: LoaderKind;

    fn new(context: LoaderContext) -> Self;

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
#[expect(dead_code, reason = "consumed by modded loaders")]
pub(crate) struct LoaderContext {
    pub cache: Cache,
    pub http: Client,
    pub downloader: Downloader,
    pub dir: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
pub struct LoaderVersion {
    pub id: String,
    pub stable: bool,
}
