use std::future::Future;

use super::patch::VersionPatch;
use super::{LoaderContext, LoaderKind};
use crate::instance::{InstanceError, LoaderVersion};

pub(crate) trait Loader: Send + Sync + 'static {
    const KIND: LoaderKind;

    fn new(context: LoaderContext) -> Self;

    fn versions(
        &self,
        game: &str,
    ) -> impl Future<Output = Result<Vec<LoaderVersion>, InstanceError>> + Send;

    fn patch(
        &self,
        game: &str,
        version: &str,
    ) -> impl Future<Output = Result<Option<VersionPatch>, InstanceError>> + Send;
}
