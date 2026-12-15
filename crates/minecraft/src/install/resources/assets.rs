use std::path::{Path, PathBuf};

use common::download::{Checksum, Downloader, Job};

use super::{Jobs, contained, single};
use crate::core::fs;
use crate::game::{AssetIndex, AssetIndexRef, GameError, GamePaths, VersionInfo};

const RESOURCES_URL: &str = "https://resources.download.minecraft.net/";

pub(in crate::install) fn index_ref(info: &VersionInfo) -> Result<&AssetIndexRef, GameError> {
    info.asset_index
        .as_ref()
        .ok_or_else(|| GameError::Internal(format!("{} has no asset index", info.id)))
}

pub(in crate::install) fn index_path(
    paths: &GamePaths,
    index: &AssetIndexRef,
) -> Result<PathBuf, GameError> {
    single(&paths.asset_indexes(), &format!("{}.json", index.id))
}

pub(in crate::install) async fn fetch_index(
    paths: &GamePaths,
    index: &AssetIndexRef,
    downloader: &Downloader,
) -> Result<AssetIndex, GameError> {
    let path = index_path(paths, index)?;
    downloader
        .fetch(
            Job::new(index.url.clone(), &path)
                .size(index.size)
                .checksum(Checksum::Sha1(index.sha1.clone())),
        )
        .await?;
    read_index(&path)
        .await
        .ok_or_else(|| GameError::Internal(format!("asset index {} is unreadable", index.id)))
}

pub(in crate::install) async fn read_index(path: &Path) -> Option<AssetIndex> {
    fs::read_json(path).await
}

pub(in crate::install) fn object_jobs(
    paths: &GamePaths,
    index: &AssetIndex,
    jobs: &mut Jobs,
) -> Result<(), GameError> {
    let objects = paths.asset_objects();
    for object in index.objects.values() {
        let relative = object
            .relative()
            .ok_or_else(|| GameError::UnsafePath(object.hash.clone()))?;
        let dest = contained(&objects, &relative)?;
        jobs.add(
            Job::new(format!("{RESOURCES_URL}{relative}"), dest)
                .size(object.size)
                .checksum(Checksum::Sha1(object.hash.clone())),
        );
    }
    Ok(())
}

pub(in crate::install) async fn copy_virtual(
    paths: &GamePaths,
    index_id: &str,
    index: &AssetIndex,
) -> Result<(), GameError> {
    let target = single(&paths.virtual_assets(), index_id)?;
    copy_objects(paths, index, &target).await
}

pub(crate) async fn map_to_resources(
    paths: &GamePaths,
    index: &AssetIndex,
    game_dir: &Path,
) -> Result<(), GameError> {
    copy_objects(paths, index, &game_dir.join("resources")).await
}

async fn copy_objects(
    paths: &GamePaths,
    index: &AssetIndex,
    target: &Path,
) -> Result<(), GameError> {
    let objects = paths.asset_objects();
    for (name, object) in &index.objects {
        let relative = object
            .relative()
            .ok_or_else(|| GameError::UnsafePath(object.hash.clone()))?;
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
                .map_err(GameError::io(parent))?;
        }
        tokio::fs::copy(&source, &dest)
            .await
            .map_err(GameError::io(&dest))?;
    }
    Ok(())
}
