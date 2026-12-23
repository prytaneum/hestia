use std::path::Path;

use chrono::{DateTime, Utc};
use tokio::fs::File;

use super::files::{ensure_inside, relative};
use super::{ServerError, ServerManager};
use crate::content::{ContentError, DIMENSIONS, is_world, last_played, suffixed, worlds_in};
use crate::core::fs;

const LEVEL_KEY: &str = "level-name";
const DEFAULT_LEVEL: &str = "world";

#[derive(Debug, Clone)]
pub struct ServerWorld {
    pub name: String,
    pub active: bool,
    pub last_played: Option<DateTime<Utc>>,
}

impl ServerManager {
    pub async fn worlds(&self, server: &str) -> Result<Vec<ServerWorld>, ServerError> {
        self.worlds_at(&self.dir(self.find(server).await?.id)).await
    }

    pub(super) async fn worlds_at(&self, root: &Path) -> Result<Vec<ServerWorld>, ServerError> {
        let level = self.level(root).await?;
        let mut found = worlds_in(root).await?;
        if found.iter().all(|(name, _)| *name != level) {
            let dir = root.join(relative(&level)?);
            if is_world(&dir) {
                let played = last_played(&dir).await;
                found.push((level.clone(), played));
            }
        }
        let names: Vec<String> = found.iter().map(|(name, _)| name.clone()).collect();
        found.retain(|(name, _)| *name == level || !is_dimension(name, &names));
        found.sort_by_cached_key(|(name, _)| (*name != level, name.to_lowercase()));
        Ok(found
            .into_iter()
            .map(|(name, last_played)| ServerWorld {
                active: name == level,
                name,
                last_played,
            })
            .collect())
    }

    pub async fn open_world(&self, server: &str, world: &str) -> Result<(File, u64), ServerError> {
        let record = self.find(server).await?;
        let _hold = self.hold(record.id).await?;
        let root = self.dir(record.id);
        let folders = folders(&root, world).await?;
        self.zip(&root, folders).await
    }

    #[tracing::instrument(skip(self))]
    pub async fn use_world(&self, server: &str, world: &str) -> Result<(), ServerError> {
        let root = self.dir(self.find(server).await?.id);
        folders(&root, world).await?;
        self.properties
            .edit(&root, |properties| {
                properties.set(LEVEL_KEY, world);
                true
            })
            .await?;
        tracing::info!("server world chosen");
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_world(&self, server: &str, world: &str) -> Result<(), ServerError> {
        let record = self.find(server).await?;
        let _hold = self.hold(record.id).await?;
        let root = self.dir(record.id);
        for folder in folders(&root, world).await? {
            let dir = root.join(folder);
            fs::retire(&dir, &self.content.staging("world"))
                .await
                .map_err(ServerError::io(&dir))?;
        }
        tracing::info!("server world removed");
        Ok(())
    }

    pub(super) async fn level(&self, root: &Path) -> Result<String, ServerError> {
        Ok(self
            .properties
            .read(root)
            .await?
            .get(LEVEL_KEY)
            .filter(|level| !level.is_empty())
            .unwrap_or_else(|| DEFAULT_LEVEL.to_owned()))
    }
}

pub(super) async fn folders(root: &Path, world: &str) -> Result<Vec<String>, ServerError> {
    let dir = relative(world)?;
    if !is_world(&root.join(&dir)) {
        return Err(ContentError::NotFound(world.to_owned()).into());
    }
    let mut folders = vec![dir.clone()];
    folders.extend(
        DIMENSIONS
            .iter()
            .map(|dimension| suffixed(&dir, dimension))
            .filter(|dimension| root.join(dimension).is_dir()),
    );
    for folder in &folders {
        ensure_inside(root, &root.join(folder)).await?;
    }
    Ok(folders
        .into_iter()
        .map(|folder| folder.to_string_lossy().into_owned())
        .collect())
}

fn is_dimension(name: &str, worlds: &[String]) -> bool {
    DIMENSIONS.iter().any(|dimension| {
        name.strip_suffix(dimension)
            .is_some_and(|world| worlds.iter().any(|name| name == world))
    })
}
