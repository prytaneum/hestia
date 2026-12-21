use std::fs::File;
use std::io::{self, BufReader, BufWriter};
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use chrono::{DateTime, Local, Utc};
use common::download::Progress;
use serde::Serialize;
use zip::CompressionMethod;
use zip::write::{SimpleFileOptions, ZipWriter};

use super::install::job;
use super::kind::entry;
use super::provider::Version;
use super::{Content, ContentError};
use crate::core::fs;

const SAVES: &str = "saves";
pub(super) const LEVEL: &str = "level.dat";
const ICON: &str = "icon.png";
const MAX_ICON: u64 = 4 * 1024 * 1024;
const BACKUPS: &str = "backups";
const SESSION_LOCK: &str = "session.lock";
const FORBIDDEN: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const FALLBACK: &str = "World";

#[derive(Debug, Clone, Serialize)]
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
        let dir = saves(root);
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(ContentError::io(&dir)(error)),
        };
        let mut worlds = Vec::new();
        while let Some(entry) = entries.next_entry().await.map_err(ContentError::io(&dir))? {
            let path = entry.path();
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if !is_world(&path) {
                continue;
            }
            let last_played = tokio::fs::metadata(path.join(LEVEL))
                .await
                .and_then(|metadata| metadata.modified())
                .ok()
                .map(DateTime::<Utc>::from);
            worlds.push((name, last_played));
        }
        Ok(worlds)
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
        let source = existing_world(root, world).await?;
        let backups = root.join(BACKUPS);
        let base = format!("{}_{world}", Local::now().format("%Y-%m-%d_%H-%M-%S"));
        let (world, target) = (world.to_owned(), backups.clone());
        let name = tokio::task::spawn_blocking(move || -> io::Result<String> {
            std::fs::create_dir_all(&target)?;
            let name = unique(&target, &base, ".zip");
            let part = target.join(format!("{name}.part"));
            let result = write(&source, &world, &part)
                .and_then(|()| std::fs::rename(&part, target.join(&name)));
            if result.is_err() {
                let _ = std::fs::remove_file(&part);
            }
            result.map(|()| name)
        })
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(ContentError::io(&backups))?;
        tracing::info!(backup = %name, "world backed up");
        Ok(name)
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
        root: &Path,
        version: &Version,
        title: &str,
        on_progress: impl FnMut(Progress),
    ) -> Result<String, ContentError> {
        let staging = self.staging("world-download");
        let job = job(&staging, version)?;
        let archive = job.dest.clone();
        let result = async {
            self.downloader.run(vec![job], on_progress).await?;
            self.unpack_world(root, &archive, title).await
        }
        .await;
        fs::discard(&staging).await;
        result
    }

    pub(crate) async fn unpack_world(
        &self,
        root: &Path,
        archive: &Path,
        fallback: &str,
    ) -> Result<String, ContentError> {
        let staging = self.staging("world");
        let result = self.place_world(root, archive, &staging, fallback).await;
        fs::discard(&staging).await;
        result
    }

    async fn place_world(
        &self,
        root: &Path,
        archive: &Path,
        staging: &Path,
        fallback: &str,
    ) -> Result<String, ContentError> {
        let (source, target) = (archive.to_path_buf(), staging.to_path_buf());
        tokio::task::spawn_blocking(move || extract(&source, &target))
            .await
            .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
            .map_err(|_| invalid(archive))?;
        let (dir, name) = find(staging, fallback).ok_or_else(|| invalid(archive))?;
        let saves = saves(root);
        tokio::fs::create_dir_all(&saves)
            .await
            .map_err(ContentError::io(&saves))?;
        let name = unique(&saves, &sanitize(&name), "");
        let destination = saves.join(&name);
        tokio::fs::rename(&dir, &destination)
            .await
            .map_err(ContentError::io(&destination))?;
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

fn is_world(dir: &Path) -> bool {
    dir.join(LEVEL).is_file()
}

fn write(source: &Path, world: &str, part: &Path) -> io::Result<()> {
    let mut writer = ZipWriter::new(BufWriter::new(File::create(part)?));
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Deflated)
        .large_file(true);
    let mut pending = vec![source.to_path_buf()];
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(entry.path());
                continue;
            }
            if !kind.is_file() || entry.file_name() == SESSION_LOCK {
                continue;
            }
            let path = entry.path();
            let relative = path
                .strip_prefix(source)
                .map_err(io::Error::other)?
                .to_string_lossy()
                .replace('\\', "/");
            writer.start_file(format!("{world}/{relative}"), options)?;
            io::copy(&mut File::open(&path)?, &mut writer)?;
        }
    }
    writer
        .finish()?
        .into_inner()
        .map_err(io::IntoInnerError::into_error)?;
    Ok(())
}

fn extract(archive: &Path, into: &Path) -> io::Result<()> {
    zip::ZipArchive::new(BufReader::new(File::open(archive)?))?
        .extract(into)
        .map_err(io::Error::from)
}

fn find(staging: &Path, fallback: &str) -> Option<(PathBuf, String)> {
    if is_world(staging) {
        return Some((staging.to_path_buf(), fallback.to_owned()));
    }
    let mut pending = vec![staging.to_path_buf()];
    for _ in 0..2 {
        let mut next = Vec::new();
        for dir in pending {
            for entry in std::fs::read_dir(&dir).ok()?.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                if is_world(&path) {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    return Some((path, name));
                }
                next.push(path);
            }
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
            if c.is_control() || FORBIDDEN.contains(&c) {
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
