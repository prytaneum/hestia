use std::path::PathBuf;

use common::error::ErrorPayload;
use minecraft::content::{ContentError, ContentKind, Target};
use minecraft::instance::{InstanceError, Instances};
use minecraft::loader::{LoaderKind, Loaders};
use uuid::Uuid;

pub struct Scope {
    pub root: PathBuf,
    pub loader: LoaderKind,
    pub target: Target,
}

pub async fn scope(instances: &Instances, id: Uuid) -> Result<Scope, InstanceError> {
    let instance = instances.get(id).await?;
    Ok(Scope {
        root: instances.dir(id),
        loader: instance.loader,
        target: Target::instance(instance.game_version, instance.loader),
    })
}

pub fn ensure(
    loaders: &Loaders,
    loader: LoaderKind,
    kind: ContentKind,
) -> Result<(), ErrorPayload> {
    if loaders.content(loader)?.contains(&kind) {
        return Ok(());
    }
    Err(ContentError::LoaderUnsupported {
        loader: loader.to_string(),
        kind,
    }
    .into())
}
