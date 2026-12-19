use std::path::PathBuf;

use common::error::ErrorPayload;
use minecraft::content::{ContentError, ContentKind, Target};
use minecraft::instance::{InstanceError, Instances};
use minecraft::loader::Loaders;
use uuid::Uuid;

pub async fn scope(instances: &Instances, id: Uuid) -> Result<(PathBuf, Target), InstanceError> {
    let instance = instances.get(id).await?;
    Ok((
        instances.dir(id),
        Target {
            game_version: Some(instance.game_version),
            loader: Some(instance.loader),
        },
    ))
}

pub fn supported(loaders: &Loaders, target: &Target) -> Result<Vec<ContentKind>, ErrorPayload> {
    match target.loader {
        Some(loader) => Ok(loaders.content(loader)?.to_vec()),
        None => Ok(Vec::new()),
    }
}

pub fn ensure(loaders: &Loaders, target: &Target, kind: ContentKind) -> Result<(), ErrorPayload> {
    match target.loader {
        Some(loader) if !loaders.content(loader)?.contains(&kind) => {
            Err(ContentError::LoaderUnsupported { loader, kind }.into())
        }
        _ => Ok(()),
    }
}
