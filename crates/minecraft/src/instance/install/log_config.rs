use std::path::PathBuf;

use common::download::{Checksum, Job};

use super::jobs::{Jobs, single};
use crate::instance::meta::VersionInfo;
use crate::instance::{InstanceError, InstancePaths};

pub(super) fn job(
    paths: &InstancePaths,
    info: &VersionInfo,
    jobs: &mut Jobs,
) -> Result<Option<PathBuf>, InstanceError> {
    let Some(config) = info.log_config() else {
        return Ok(None);
    };
    let dest = single(&paths.log_configs(), &config.file.id)?;
    jobs.add(
        Job::new(config.file.url.clone(), &dest)
            .size(config.file.size)
            .checksum(Checksum::Sha1(config.file.sha1.clone())),
    );
    Ok(Some(dest))
}
