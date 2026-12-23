use std::path::{Path, PathBuf};

use async_trait::async_trait;

use super::{curseforge, launcher};
use crate::core::fs;
use crate::instance::InstanceError;
use crate::instance::import::importer::Importer;
use crate::instance::import::{Candidate, ImportFiles};
use crate::loader::Loaders;

const GAME_FILES: [&str; 3] = ["options.txt", "saves", "mods"];

pub(crate) struct Folder;

#[async_trait]
impl Importer for Folder {
    fn id(&self) -> &str {
        "folder"
    }

    fn name(&self) -> Option<&str> {
        None
    }

    fn roots(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    async fn scan(&self, root: &Path, loaders: &Loaders) -> Result<Vec<Candidate>, InstanceError> {
        if let Some(candidate) = read(root, loaders).await {
            return Ok(vec![candidate]);
        }
        let mut entries = tokio::fs::read_dir(root)
            .await
            .map_err(InstanceError::io(root))?;
        let mut found = Vec::new();
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(InstanceError::io(root))?
        {
            found.extend(read(&entry.path(), loaders).await);
        }
        Ok(found)
    }
}

async fn read(dir: &Path, loaders: &Loaders) -> Option<Candidate> {
    let dir = fs::canonical(dir).await.ok()?;
    if !dir.is_dir() {
        return None;
    }
    if let Some(candidate) = curseforge::read(&dir).await {
        return Some(candidate);
    }
    if let Some(candidate) = launcher::read(&dir, loaders).await {
        return Some(candidate);
    }
    GAME_FILES
        .iter()
        .any(|name| dir.join(name).exists())
        .then(|| bare(&dir))
}

pub(super) fn bare(dir: &Path) -> Candidate {
    let folder = dir
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    Candidate {
        name: folder.trim_start_matches('.').to_owned(),
        folder,
        game_version: None,
        loader: None,
        loader_name: None,
        loader_version: None,
        icon: None,
        memory_max: None,
        jvm_args: None,
        resolution: None,
        pack: None,
        files: ImportFiles::folder(dir.to_path_buf()),
    }
}
