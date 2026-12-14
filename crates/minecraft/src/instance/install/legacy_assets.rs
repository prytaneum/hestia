use std::path::Path;

use super::jobs::{contained, single};
use crate::instance::meta::AssetIndex;
use crate::instance::{InstanceError, InstancePaths};

pub(super) async fn copy_virtual(
    paths: &InstancePaths,
    index_id: &str,
    index: &AssetIndex,
) -> Result<(), InstanceError> {
    let target = single(&paths.virtual_assets(), index_id)?;
    copy_objects(paths, index, &target).await
}

pub(crate) async fn map_to_resources(
    paths: &InstancePaths,
    index: &AssetIndex,
    game_dir: &Path,
) -> Result<(), InstanceError> {
    copy_objects(paths, index, &game_dir.join("resources")).await
}

async fn copy_objects(
    paths: &InstancePaths,
    index: &AssetIndex,
    target: &Path,
) -> Result<(), InstanceError> {
    let objects = paths.asset_objects();
    for (name, object) in &index.objects {
        let relative = object
            .relative()
            .ok_or_else(|| InstanceError::UnsafePath(object.hash.clone()))?;
        let source = contained(&objects, &relative)?;
        let dest = contained(target, name)?;
        if tokio::fs::metadata(&dest)
            .await
            .is_ok_and(|metadata| metadata.len() == object.size)
        {
            continue;
        }
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(InstanceError::io(parent))?;
        }
        tokio::fs::copy(&source, &dest)
            .await
            .map_err(InstanceError::io(&dest))?;
    }
    Ok(())
}
