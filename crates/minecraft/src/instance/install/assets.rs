use std::path::PathBuf;

use common::download::{Checksum, Downloader, Job};

use super::jobs::{Jobs, contained, single};
use crate::instance::meta::{AssetIndex, AssetIndexRef, VersionInfo};
use crate::instance::{InstanceError, InstancePaths};

const RESOURCES_URL: &str = "https://resources.download.minecraft.net/";

pub(super) fn index_ref(info: &VersionInfo) -> Result<&AssetIndexRef, InstanceError> {
    info.asset_index
        .as_ref()
        .ok_or_else(|| InstanceError::Internal(format!("{} has no asset index", info.id)))
}

pub(super) fn index_path(
    paths: &InstancePaths,
    index: &AssetIndexRef,
) -> Result<PathBuf, InstanceError> {
    single(&paths.asset_indexes(), &format!("{}.json", index.id))
}

pub(super) async fn fetch_index(
    paths: &InstancePaths,
    index: &AssetIndexRef,
    downloader: &Downloader,
) -> Result<AssetIndex, InstanceError> {
    let path = index_path(paths, index)?;
    downloader
        .fetch(
            Job::new(index.url.clone(), &path)
                .size(index.size)
                .checksum(Checksum::Sha1(index.sha1.clone())),
        )
        .await?;
    read_index(&path)
        .await?
        .ok_or_else(|| InstanceError::Internal(format!("asset index {} is unreadable", index.id)))
}

pub(super) async fn read_index(
    path: &std::path::Path,
) -> Result<Option<AssetIndex>, InstanceError> {
    let bytes = match tokio::fs::read(path).await {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(InstanceError::io(path)(error)),
    };
    match serde_json::from_slice(&bytes) {
        Ok(index) => Ok(Some(index)),
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "invalid asset index");
            Ok(None)
        }
    }
}

pub(super) fn object_jobs(
    paths: &InstancePaths,
    index: &AssetIndex,
    jobs: &mut Jobs,
) -> Result<(), InstanceError> {
    let objects = paths.asset_objects();
    for object in index.objects.values() {
        let relative = object
            .relative()
            .ok_or_else(|| InstanceError::UnsafePath(object.hash.clone()))?;
        let dest = contained(&objects, &relative)?;
        jobs.add(
            Job::new(format!("{RESOURCES_URL}{relative}"), dest)
                .size(object.size)
                .checksum(Checksum::Sha1(object.hash.clone())),
        );
    }
    Ok(())
}
