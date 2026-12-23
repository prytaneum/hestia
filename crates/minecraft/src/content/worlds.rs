use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use ts_rs::TS;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use chrono::{DateTime, Local, Utc};
use common::download::Progress;
use serde::Serialize;

use super::install::job;
use super::kind::entry;
use super::provider::Version;
use super::{Content, ContentError};
use crate::core::archive::{archive, extract};
use crate::core::fs;

const SAVES: &str = "saves";
pub(super) const LEVEL: &str = "level.dat";
const ICON: &str = "icon.png";
const MAX_ICON: u64 = 4 * 1024 * 1024;
const BACKUPS: &str = "backups";
const FALLBACK: &str = "World";
pub(crate) const DIMENSIONS: [&str; 2] = ["_nether", "_the_end"];

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub name: String,
    pub last_played: Option<DateTime<Utc>>,
    pub icon: Option<String>,
}

impl Content {
    pub async fn worlds(&self, root: &Path) -> Result<Vec<World>, ContentError> {
        let mut worlds = Vec::new();
        for (name, last_played) in self.world_dates(root).await? {
            let icon = self.world_icon(root, &name).await;
            worlds.push(World {
                name,
                last_played,
                icon,
            });
        }
        worlds.sort_by_key(|world| std::cmp::Reverse(world.last_played));
        Ok(worlds)
    }

    pub(crate) async fn world_dates(
        &self,
        root: &Path,
    ) -> Result<Vec<(String, Option<DateTime<Utc>>)>, ContentError> {
        worlds_in(&saves(root)).await
    }

    pub(crate) async fn world_icon(&self, root: &Path, world: &str) -> Option<String> {
        let path = entry(&saves(root), world).ok()?.join(ICON);
        let bytes = fs::read_limited(&path, MAX_ICON).await.ok()??;
        Some(format!(
            "data:image/png;base64,{}",
            BASE64_STANDARD.encode(bytes)
        ))
    }

    pub async fn backup_world(&self, root: &Path, world: &str) -> Result<String, ContentError> {
        existing_world(root, world).await?;
        let source = saves(root);
        let backups = root.join(BACKUPS);
        let base = format!("{}_{world}", Local::now().format("%Y-%m-%d_%H-%M-%S"));
        let world = world.to_owned();
        fs::blocking(move || {
            let failed = |error| ContentError::io(&backups)(error);
            std::fs::create_dir_all(&backups).map_err(failed)?;
            let name = unique(&backups, &base, ".zip");
            let part = backups.join(format!("{name}.part"));
            let result = File::create(&part)
                .and_then(|file| archive(&source, &[source.join(&world)], file, &mut |_, _| Ok(())))
                .map_err(failed)
                .and_then(|archived| match archived.skipped {
                    skipped if skipped.is_empty() => {
                        common::fs::rename(&part, &backups.join(&name)).map_err(failed)
                    }
                    skipped => Err(ContentError::Unarchived(skipped)),
                });
            if result.is_err() {
                let _ = std::fs::remove_file(&part);
            }
            result?;
            tracing::info!(backup = %name, "world backed up");
            Ok(name)
        })
        .await
    }

    pub async fn remove_world(&self, root: &Path, world: &str) -> Result<(), ContentError> {
        let dir = existing_world(root, world).await?;
        fs::retire(&dir, &self.staging("world"))
            .await
            .map_err(ContentError::io(&dir))?;
        tracing::info!(world, "world removed");
        Ok(())
    }

    pub(crate) async fn install_world(
        &self,
        saves: &Path,
        version: &Version,
        title: &str,
        on_progress: impl FnMut(Progress),
    ) -> Result<String, ContentError> {
        let staging = self.staging("world-download");
        let job = job(&staging, version)?;
        let archive = job.dest.clone();
        let result = async {
            self.downloader.run(vec![job], on_progress).await?;
            self.unpack_world(saves, &archive, title, &[]).await
        }
        .await;
        fs::discard(&staging).await;
        result
    }

    pub(crate) async fn unpack_world(
        &self,
        saves: &Path,
        archive: &Path,
        fallback: &str,
        dimensions: &[&str],
    ) -> Result<String, ContentError> {
        let staging = self.staging("world");
        let result = self
            .place_world(saves, archive, &staging, fallback, dimensions)
            .await;
        fs::discard(&staging).await;
        result
    }

    async fn place_world(
        &self,
        saves: &Path,
        archive: &Path,
        staging: &Path,
        fallback: &str,
        dimensions: &[&str],
    ) -> Result<String, ContentError> {
        let (source, target) = (archive.to_path_buf(), staging.to_path_buf());
        fs::blocking(move || extract(&source, &target))
            .await
            .map_err(|_| invalid(archive))?;
        let (dir, name) = find(staging, fallback).ok_or_else(|| invalid(archive))?;
        tokio::fs::create_dir_all(saves)
            .await
            .map_err(ContentError::io(saves))?;
        let name = unique(saves, &sanitize(&name), "");
        let destination = saves.join(&name);
        fs::rename(&dir, &destination)
            .await
            .map_err(ContentError::io(&destination))?;
        for dimension in dimensions {
            let source = suffixed(&dir, dimension);
            if is_world(&source) {
                let destination = suffixed(&destination, dimension);
                fs::rename(&source, &destination)
                    .await
                    .map_err(ContentError::io(&destination))?;
            }
        }
        tracing::info!(world = %name, "world installed");
        Ok(name)
    }
}

pub(crate) fn saves(root: &Path) -> PathBuf {
    root.join(SAVES)
}

pub(crate) async fn existing_world(root: &Path, world: &str) -> Result<PathBuf, ContentError> {
    let dir = entry(&saves(root), world)?;
    if tokio::fs::try_exists(dir.join(LEVEL))
        .await
        .unwrap_or(false)
    {
        Ok(dir)
    } else {
        Err(ContentError::NotFound(world.to_owned()))
    }
}

pub(crate) async fn worlds_in(
    dir: &Path,
) -> Result<Vec<(String, Option<DateTime<Utc>>)>, ContentError> {
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(ContentError::io(dir)(error)),
    };
    let mut worlds = Vec::new();
    while let Some(entry) = entries.next_entry().await.map_err(ContentError::io(dir))? {
        let path = entry.path();
        if let Ok(name) = entry.file_name().into_string()
            && is_world(&path)
        {
            worlds.push((name, last_played(&path).await));
        }
    }
    Ok(worlds)
}

pub(crate) async fn last_played(world: &Path) -> Option<DateTime<Utc>> {
    let metadata = tokio::fs::metadata(world.join(LEVEL)).await.ok()?;
    metadata.modified().ok().map(DateTime::<Utc>::from)
}

pub(crate) fn is_world(dir: &Path) -> bool {
    dir.join(LEVEL).is_file()
}

pub(crate) fn suffixed(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

fn find(staging: &Path, fallback: &str) -> Option<(PathBuf, String)> {
    if is_world(staging) {
        return Some((staging.to_path_buf(), fallback.to_owned()));
    }
    let mut pending = vec![staging.to_path_buf()];
    for _ in 0..2 {
        let mut worlds = Vec::new();
        let mut next = Vec::new();
        for dir in pending {
            for entry in std::fs::read_dir(&dir).ok()?.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                if is_world(&path) {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    worlds.push((path, name));
                } else {
                    next.push(path);
                }
            }
        }
        if let Some(world) = worlds.into_iter().min_by(|a, b| a.1.cmp(&b.1)) {
            return Some(world);
        }
        pending = next;
    }
    None
}

fn invalid(archive: &Path) -> ContentError {
    ContentError::InvalidArchive(
        archive
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
    )
}

fn sanitize(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || fs::FORBIDDEN.contains(&c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    if trimmed.is_empty() {
        FALLBACK.to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn unique(dir: &Path, base: &str, extension: &str) -> String {
    let mut count = 1;
    loop {
        let candidate = if count == 1 {
            format!("{base}{extension}")
        } else {
            format!("{base} ({count}){extension}")
        };
        if !dir.join(&candidate).exists() {
            return candidate;
        }
        count += 1;
    }
}
