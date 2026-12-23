use std::path::{Path, PathBuf};

use async_trait::async_trait;

use super::instance;
use crate::core::ini;
use crate::instance::InstanceError;
use crate::instance::icon::read_png;
use crate::instance::import::importer::Importer;
use crate::instance::import::{Candidate, ImportFiles};
use crate::loader::Loaders;

const INSTANCES: &str = "instances";
const GAME_DIRS: [&str; 2] = ["minecraft", ".minecraft"];

pub(crate) struct Prism {
    id: &'static str,
    name: &'static str,
    config: &'static str,
    roots: Vec<PathBuf>,
}

impl Prism {
    pub(crate) fn new(
        id: &'static str,
        name: &'static str,
        config: &'static str,
        roots: impl IntoIterator<Item = Option<PathBuf>>,
    ) -> Self {
        Self {
            id,
            name,
            config,
            roots: roots.into_iter().flatten().collect(),
        }
    }
}

#[async_trait]
impl Importer for Prism {
    fn id(&self) -> &str {
        self.id
    }

    fn name(&self) -> Option<&str> {
        Some(self.name)
    }

    fn roots(&self) -> Vec<PathBuf> {
        self.roots.clone()
    }

    async fn scan(&self, root: &Path, _: &Loaders) -> Result<Vec<Candidate>, InstanceError> {
        let instances = root.join(
            tokio::fs::read_to_string(root.join(self.config))
                .await
                .ok()
                .and_then(|text| ini::parse(&text).remove("InstanceDir"))
                .filter(|dir| !dir.is_empty())
                .unwrap_or_else(|| INSTANCES.to_owned()),
        );
        let mut entries = tokio::fs::read_dir(&instances)
            .await
            .map_err(|_| InstanceError::ImportNotFound(instances.display().to_string()))?;
        let mut found = Vec::new();
        while let Some(entry) = entries
            .next_entry()
            .await
            .map_err(InstanceError::io(&instances))?
        {
            if let Some(candidate) = read(root, &entry.path()).await {
                found.push(candidate);
            }
        }
        Ok(found)
    }
}

async fn read(root: &Path, dir: &Path) -> Option<Candidate> {
    let cfg = tokio::fs::read_to_string(dir.join("instance.cfg"))
        .await
        .ok()?;
    let pack = tokio::fs::read(dir.join("mmc-pack.json")).await.ok()?;
    let mut game = None;
    for name in GAME_DIRS {
        let path = dir.join(name);
        if tokio::fs::metadata(&path)
            .await
            .is_ok_and(|metadata| metadata.is_dir())
        {
            game = Some(path);
            break;
        }
    }
    let folder = dir.file_name()?.to_string_lossy().into_owned();
    let parsed = instance::parse(folder, &cfg, &pack, ImportFiles::folder(game?))?;
    let mut candidate = parsed.candidate;
    if let Some(key) = parsed.icon_key {
        candidate.icon = read_png(&root.join("icons").join(format!("{key}.png"))).await;
    }
    Some(candidate)
}
