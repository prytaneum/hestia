use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use common::download::{Checksum, Job};

use crate::core::fs;
use crate::game::{Artifact, GameError};

#[derive(Default)]
pub(super) struct Jobs {
    by_dest: BTreeMap<PathBuf, Job>,
}

impl Jobs {
    pub(super) fn add(&mut self, job: Job) {
        self.by_dest.entry(job.dest.clone()).or_insert(job);
    }

    pub(super) fn artifact(
        &mut self,
        root: &Path,
        artifact: &Artifact,
    ) -> Result<PathBuf, GameError> {
        let relative = artifact
            .path
            .as_deref()
            .ok_or_else(|| GameError::UnsafePath(artifact.url.clone()))?;
        let dest = contained(root, relative)?;
        let mut job = Job::new(artifact.url.clone(), &dest);
        job.size = artifact.size;
        job.checksum = artifact.sha1.clone().map(Checksum::Sha1);
        self.add(job);
        Ok(dest)
    }

    pub(super) fn dests(&self) -> impl Iterator<Item = &Path> {
        self.by_dest.keys().map(PathBuf::as_path)
    }

    pub(super) fn len(&self) -> usize {
        self.by_dest.len()
    }

    pub(super) fn into_vec(self) -> Vec<Job> {
        self.by_dest.into_values().collect()
    }
}

pub(super) fn contained(root: &Path, relative: &str) -> Result<PathBuf, GameError> {
    fs::contained(Path::new(relative))
        .map(|path| root.join(path))
        .ok_or_else(|| GameError::UnsafePath(relative.to_owned()))
}

pub(super) fn single(root: &Path, name: &str) -> Result<PathBuf, GameError> {
    if fs::is_single(name) {
        Ok(root.join(name))
    } else {
        Err(GameError::UnsafePath(name.to_owned()))
    }
}
