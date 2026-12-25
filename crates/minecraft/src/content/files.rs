use std::collections::HashMap;
use std::io;
use std::path::Path;
use ts_rs::TS;

use futures_util::{StreamExt, TryStreamExt, stream};
use serde::Serialize;

use super::hash::{HashedFile, concurrency};
use super::identity::Matches;
use super::kind::entry;
use super::{Content, ContentError, ContentKind, Location, Source};

pub(crate) const DISABLED: &str = ".disabled";

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ContentFile {
    pub file_name: String,
    pub name: String,
    pub enabled: bool,
    pub size: u64,
    pub source: Option<Source>,
    pub sources: Vec<Source>,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalFile {
    pub file_name: String,
    pub enabled: bool,
    pub size: u64,
    pub hashed: Option<HashedFile>,
}

impl Content {
    pub async fn list(&self, location: &Location) -> Result<Vec<ContentFile>, ContentError> {
        let local = scan(&location.dir, location.kind).await?;
        let matches = self.identify(&local, Some(location.kind)).await;
        let tracked = self.tracked(location.owner, &matches).await?;
        let mut listed: Vec<ContentFile> = local
            .into_iter()
            .map(|file| ContentFile::new(file, &tracked, &matches))
            .collect();
        listed.sort_by_cached_key(|file| file.name.to_lowercase());
        Ok(listed)
    }

    pub(crate) async fn recognized_all(&self, location: &Location) -> Result<bool, ContentError> {
        for file in scan(&location.dir, location.kind).await? {
            if let Some(hashed) = &file.hashed
                && !self.settled(&hashed.key, location.kind).await
            {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub(crate) async fn contains(
        &self,
        location: &Location,
        file_name: &str,
    ) -> Result<bool, ContentError> {
        let path = entry(&location.dir, file_name)?;
        match tokio::fs::metadata(&path).await {
            Ok(metadata) => Ok(location.kind.accepts(file_name, metadata.is_dir())),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(ContentError::io(&path)(error)),
        }
    }

    pub async fn toggle(
        &self,
        location: &Location,
        file_name: &str,
        enabled: bool,
    ) -> Result<String, ContentError> {
        if !enabled && location.kind == ContentKind::DataPack {
            let path = entry(&location.dir, file_name)?;
            if tokio::fs::metadata(&path)
                .await
                .is_ok_and(|metadata| metadata.is_dir())
            {
                return Err(ContentError::FolderPack(file_name.to_owned()));
            }
        }
        toggle(&location.dir, file_name, enabled).await
    }

    pub async fn remove(&self, location: &Location, file_name: &str) -> Result<(), ContentError> {
        remove(&location.dir, file_name).await
    }
}

impl ContentFile {
    pub(super) fn new(
        file: LocalFile,
        tracked: &HashMap<String, Source>,
        matches: &Matches,
    ) -> Self {
        let key = file.hashed.as_ref().map(|hashed| &hashed.key);
        let source = key.and_then(|key| tracked.get(key)).cloned();
        let sources = key.and_then(|key| matches.get(key)).cloned();
        let name = source.as_ref().map_or_else(
            || display_name(&file.file_name),
            |source| source.title.clone(),
        );
        Self {
            name,
            enabled: file.enabled,
            size: file.size,
            source,
            sources: sources.unwrap_or_default(),
            file_name: file.file_name,
        }
    }
}

pub(crate) async fn scan(dir: &Path, kind: ContentKind) -> Result<Vec<LocalFile>, ContentError> {
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(ContentError::io(dir)(error)),
    };
    let mut found = Vec::new();
    while let Some(entry) = entries.next_entry().await.map_err(ContentError::io(dir))? {
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        let path = entry.path();
        let metadata = match tokio::fs::metadata(&path).await {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(ContentError::io(&path)(error)),
        };
        if kind.accepts(&file_name, metadata.is_dir()) {
            found.push((file_name, path, metadata));
        }
    }
    stream::iter(found)
        .map(|(file_name, path, metadata)| async move {
            let hashed = if metadata.is_dir() {
                None
            } else {
                Some(HashedFile::read(path).await?)
            };
            Ok(LocalFile {
                enabled: !file_name.ends_with(DISABLED),
                size: if metadata.is_dir() { 0 } else { metadata.len() },
                hashed,
                file_name,
            })
        })
        .buffered(concurrency())
        .try_collect()
        .await
}

pub(crate) async fn toggle(
    dir: &Path,
    file_name: &str,
    enabled: bool,
) -> Result<String, ContentError> {
    let current = entry(dir, file_name)?;
    let base = base_name(file_name);
    let next_name = if enabled {
        base.to_owned()
    } else {
        format!("{base}{DISABLED}")
    };
    if next_name == file_name {
        return Ok(next_name);
    }
    let next = entry(dir, &next_name)?;
    crate::core::fs::rename(&current, &next)
        .await
        .map_err(|error| missing(file_name, &current, error))?;
    Ok(next_name)
}

pub(crate) async fn remove(dir: &Path, file_name: &str) -> Result<(), ContentError> {
    let path = entry(dir, file_name)?;
    let metadata = tokio::fs::metadata(&path)
        .await
        .map_err(|error| missing(file_name, &path, error))?;
    if metadata.is_dir() {
        tokio::fs::remove_dir_all(&path).await
    } else {
        tokio::fs::remove_file(&path).await
    }
    .map_err(ContentError::io(&path))
}

pub(crate) async fn copy_in(
    dir: &Path,
    kind: ContentKind,
    source: &Path,
) -> Result<String, ContentError> {
    let name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| ContentError::InvalidName(source.display().to_string()))?
        .to_owned();
    if !kind.accepts(&name, false) {
        return Err(ContentError::UnsupportedFile(name));
    }
    let target = entry(dir, &name)?;
    tokio::fs::create_dir_all(dir)
        .await
        .map_err(ContentError::io(dir))?;
    let part = dir.join(format!("{name}.{}.part", uuid::Uuid::new_v4()));
    let copied = match tokio::fs::copy(source, &part).await {
        Ok(_) => crate::core::fs::rename(&part, &target).await,
        Err(error) => Err(error),
    };
    if let Err(error) = copied {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(ContentError::io(&target)(error));
    }
    Ok(name)
}

pub(crate) fn display_name(file_name: &str) -> String {
    Path::new(base_name(file_name)).file_stem().map_or_else(
        || file_name.to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

pub(crate) fn base_name(file_name: &str) -> &str {
    file_name.strip_suffix(DISABLED).unwrap_or(file_name)
}

fn missing(name: &str, path: &Path, error: io::Error) -> ContentError {
    if error.kind() == io::ErrorKind::NotFound {
        ContentError::NotFound(name.to_owned())
    } else {
        ContentError::io(path)(error)
    }
}
