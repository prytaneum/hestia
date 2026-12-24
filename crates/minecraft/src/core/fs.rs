use std::collections::HashMap;
use std::fs::File;
use std::hash::Hash;
use std::io::{self, Read, Seek};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use chrono::NaiveDateTime;
use serde::Serialize;
use serde::de::DeserializeOwned;
use tokio::io::AsyncReadExt;
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};
use zip::ZipArchive;
use zip::read::ZipFile;

pub(crate) const FORBIDDEN: &[char] = &['/', '\\', ':', '*', '?', '"', '<', '>', '|'];
const DEVICES: [&str; 4] = ["con", "prn", "aux", "nul"];
const NUMBERED_DEVICES: [&str; 2] = ["com", "lpt"];

pub(crate) async fn commit(staged: &Path, target: &Path, trash: &Path) -> io::Result<()> {
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    if !tokio::fs::try_exists(target).await.unwrap_or(false) {
        return rename(staged, target).await;
    }

    rename(target, trash).await?;
    if let Err(error) = rename(staged, target).await {
        if let Err(restore) = rename(trash, target).await {
            tracing::error!(%restore, "failed to restore previous directory");
        }
        return Err(error);
    }
    discard(trash).await;
    Ok(())
}

pub(crate) async fn retire(target: &Path, trash: &Path) -> io::Result<()> {
    if let Some(parent) = trash.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    rename(target, trash).await?;
    discard(trash).await;
    Ok(())
}

pub(crate) async fn discard(path: &Path) {
    if let Err(error) = tokio::fs::remove_dir_all(path).await
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(path = %path.display(), %error, "failed to remove directory, left for startup cleanup");
    }
}

pub(crate) async fn rename(from: &Path, to: &Path) -> io::Result<()> {
    let (from, to) = (from.to_path_buf(), to.to_path_buf());
    blocking(move || common::fs::rename(&from, &to)).await
}

pub(crate) fn contained(relative: &Path) -> Option<PathBuf> {
    let mut normalized = PathBuf::new();
    for component in relative.components() {
        match component {
            Component::Normal(part) => normalized.push(part),
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    (!normalized.as_os_str().is_empty()).then_some(normalized)
}

pub(crate) fn is_single(name: &str) -> bool {
    let mut components = Path::new(name).components();
    matches!(
        (components.next(), components.next()),
        (Some(Component::Normal(_)), None)
    )
}

pub(crate) fn is_portable(name: &str) -> bool {
    is_single(name)
        && !name.contains(|c: char| c.is_control() || FORBIDDEN.contains(&c))
        && !name.ends_with(['.', ' '])
        && !is_device(name)
}

fn is_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end();
    let stem = stem.to_ascii_lowercase();
    DEVICES.contains(&stem.as_str())
        || NUMBERED_DEVICES.iter().any(|device| {
            stem.strip_prefix(device)
                .is_some_and(|number| matches!(number.as_bytes(), [b'1'..=b'9']))
        })
}

pub(crate) struct Locks<K> {
    held: Mutex<HashMap<K, Arc<AsyncMutex<()>>>>,
}

impl<K> Default for Locks<K> {
    fn default() -> Self {
        Self {
            held: Mutex::new(HashMap::new()),
        }
    }
}

impl<K: Eq + Hash + Clone> Locks<K> {
    pub(crate) async fn acquire(&self, key: &K) -> OwnedMutexGuard<()> {
        let lock = self
            .held
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(key.clone())
            .or_default()
            .clone();
        lock.lock_owned().await
    }
}

pub(crate) async fn read_limited(path: &Path, limit: u64) -> io::Result<Option<Vec<u8>>> {
    let file = match tokio::fs::File::open(path).await {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).await?;
    if u64::try_from(bytes.len()).is_ok_and(|size| size > limit) {
        return Err(io::Error::new(
            io::ErrorKind::FileTooLarge,
            "file is too large",
        ));
    }
    Ok(Some(bytes))
}

pub(crate) async fn read_json<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let bytes = match tokio::fs::read(path).await {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "failed to read file");
            return None;
        }
    };
    serde_json::from_slice(&bytes)
        .inspect_err(
            |error| tracing::warn!(path = %path.display(), %error, "discarding invalid file"),
        )
        .ok()
}

pub(crate) async fn write_json<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    write_atomic(path, &serde_json::to_vec_pretty(value)?).await
}

pub(crate) async fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (path, bytes) = (path.to_path_buf(), bytes.to_vec());
    blocking(move || common::fs::write_atomic(&path, &bytes)).await
}

pub(crate) async fn write_private(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (path, bytes) = (path.to_path_buf(), bytes.to_vec());
    blocking(move || common::fs::write_private(&path, &bytes)).await
}

pub(crate) async fn canonical(path: &Path) -> io::Result<PathBuf> {
    let path = path.to_path_buf();
    blocking(move || common::fs::canonical(&path)).await
}

#[derive(Default)]
pub(crate) struct Usage {
    pub size: u64,
    pub modified: Option<SystemTime>,
}

pub(crate) async fn usage(dir: &Path) -> Usage {
    let mut pending = vec![dir.to_path_buf()];
    blocking(move || {
        let mut usage = Usage::default();
        while let Some(path) = pending.pop() {
            let Ok(metadata) = std::fs::symlink_metadata(&path) else {
                continue;
            };
            usage.modified = usage.modified.max(metadata.modified().ok());
            if metadata.is_file() {
                usage.size += metadata.len();
            } else if metadata.is_dir()
                && let Ok(entries) = std::fs::read_dir(&path)
            {
                pending.extend(entries.flatten().map(|entry| entry.path()));
            }
        }
        usage
    })
    .await
}

pub(crate) async fn available(dir: &Path) -> io::Result<u64> {
    let dir = dir.to_path_buf();
    blocking(move || fs4::available_space(&dir)).await
}

pub(crate) async fn is_inside(root: &Path, path: &Path) -> io::Result<bool> {
    let root = canonical(root).await?;
    for path in path.ancestors() {
        match canonical(path).await {
            Ok(found) => return Ok(found.starts_with(&root)),
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            Err(_) if tokio::fs::symlink_metadata(path).await.is_ok() => return Ok(false),
            Err(_) => {}
        }
    }
    Ok(false)
}

pub(crate) async fn blocking<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    tokio::task::spawn_blocking(work)
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
}

pub(crate) fn unzip<R: Read + Seek>(
    zip: &mut ZipArchive<R>,
    prefix: &Path,
    root: &Path,
    place: impl Fn(PathBuf) -> Option<PathBuf>,
    mut on_bytes: impl FnMut(u64) -> io::Result<()>,
) -> io::Result<()> {
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        let Some(name) = entry.enclosed_name() else {
            continue;
        };
        let Some(relative) = name.strip_prefix(prefix).ok().and_then(contained) else {
            continue;
        };
        let target = root.join(relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&target)?;
            continue;
        }
        let Some(target) = place(target) else {
            continue;
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = File::create(target)?;
        let bytes = io::copy(&mut entry, &mut file)?;
        if let Some(modified) = modified(&entry) {
            let _ = file.set_modified(modified);
        }
        on_bytes(bytes)?;
    }
    Ok(())
}

fn modified<R: Read>(entry: &ZipFile<'_, R>) -> Option<SystemTime> {
    let modified = NaiveDateTime::try_from(entry.last_modified()?).ok()?;
    Some(modified.and_utc().into())
}
