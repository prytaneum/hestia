use std::fmt::Write;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use ts_rs::TS;

use serde::Serialize;
use sha1::{Digest, Sha1};

use super::kind::entry;
use super::provider::Fingerprint;
use super::{Content, ContentError, ContentKind, Location, Source};

pub(crate) const DISABLED: &str = ".disabled";
const CHUNK: usize = 64 * 1024;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ContentFile {
    pub file_name: String,
    pub name: String,
    pub enabled: bool,
    pub size: u64,
    pub source: Option<Source>,
}

#[derive(Debug, Clone)]
pub(crate) struct LocalFile {
    pub file_name: String,
    pub enabled: bool,
    pub size: u64,
    pub hashes: Option<Hashes>,
}

#[derive(Debug, Clone)]
pub(crate) struct Hashes {
    pub sha1: String,
    pub fingerprint: u32,
}

impl Content {
    pub async fn list(&self, location: &Location) -> Result<Vec<ContentFile>, ContentError> {
        let local = scan(&location.dir, location.kind).await?;
        let sources = self.identify(&local).await;
        let mut listed: Vec<ContentFile> = local
            .into_iter()
            .map(|file| {
                let source = file
                    .hashes
                    .as_ref()
                    .and_then(|hashes| sources.get(&hashes.sha1))
                    .cloned();
                ContentFile::new(file, source)
            })
            .collect();
        listed.sort_by_cached_key(|file| file.name.to_lowercase());
        Ok(listed)
    }

    pub(crate) async fn recognized_all(&self, location: &Location) -> Result<bool, ContentError> {
        for file in scan(&location.dir, location.kind).await? {
            if let Some(hashes) = &file.hashes
                && !self.index.settled(&hashes.sha1).await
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
    fn new(file: LocalFile, source: Option<Source>) -> Self {
        let name = source.as_ref().map_or_else(
            || display_name(&file.file_name),
            |source| source.title.clone(),
        );
        Self {
            name,
            enabled: file.enabled,
            size: file.size,
            source,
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
    let mut files = Vec::new();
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
        if !kind.accepts(&file_name, metadata.is_dir()) {
            continue;
        }
        let hashes = if metadata.is_dir() {
            None
        } else {
            Some(hash_file(&path).await?)
        };
        files.push(LocalFile {
            enabled: !file_name.ends_with(DISABLED),
            size: if metadata.is_dir() { 0 } else { metadata.len() },
            hashes,
            file_name,
        });
    }
    Ok(files)
}

pub(crate) async fn hash_file(path: &Path) -> Result<Hashes, ContentError> {
    let owned = path.to_path_buf();
    tokio::task::spawn_blocking(move || hash(&owned))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(ContentError::io(path))
}

pub(crate) fn is_sha1(value: &str) -> bool {
    value.len() == 40 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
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

fn hash(path: &Path) -> io::Result<Hashes> {
    let mut sha1 = Sha1::new();
    let mut counted = 0;
    chunks(path, |chunk| {
        sha1.update(chunk);
        counted += Fingerprint::counted(chunk);
    })?;
    let mut fingerprint = Fingerprint::new(counted);
    chunks(path, |chunk| fingerprint.update(chunk))?;
    let sha1 = sha1
        .finalize()
        .iter()
        .fold(String::with_capacity(40), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        });
    Ok(Hashes {
        sha1,
        fingerprint: fingerprint.finish(),
    })
}

fn chunks(path: &Path, mut each: impl FnMut(&[u8])) -> io::Result<()> {
    let mut file = File::open(path)?;
    let mut buffer = vec![0; CHUNK];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(());
        }
        each(&buffer[..read]);
    }
}

fn missing(name: &str, path: &Path, error: io::Error) -> ContentError {
    if error.kind() == io::ErrorKind::NotFound {
        ContentError::NotFound(name.to_owned())
    } else {
        ContentError::io(path)(error)
    }
}
