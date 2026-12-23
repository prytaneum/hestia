use std::io::{self, ErrorKind, Seek};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use tokio::fs::File;
use tokio::io::AsyncRead;

use super::{ServerError, ServerManager};
use crate::content::ContentError;
use crate::core::archive::{Archived, archive};
use crate::core::fs;

const REMOVED: &str = "removed";

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub directory: bool,
    pub size: u64,
    pub modified: Option<DateTime<Utc>>,
}

impl ServerManager {
    pub async fn files(&self, server: &str, path: &str) -> Result<Vec<FileEntry>, ServerError> {
        let dir = self.existing(server, path).await?;
        let mut entries = tokio::fs::read_dir(&dir).await.map_err(failed(path))?;
        let mut files = Vec::new();
        while let Some(entry) = entries.next_entry().await.map_err(failed(path))? {
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            let metadata = match tokio::fs::metadata(entry.path()).await {
                Ok(metadata) => metadata,
                Err(_) => match entry.metadata().await {
                    Ok(metadata) => metadata,
                    Err(_) => continue,
                },
            };
            files.push(FileEntry {
                name,
                directory: metadata.is_dir(),
                size: if metadata.is_dir() { 0 } else { metadata.len() },
                modified: metadata.modified().ok().map(DateTime::<Utc>::from),
            });
        }
        files.sort_by_cached_key(|file| (!file.directory, file.name.to_lowercase()));
        Ok(files)
    }

    pub async fn open_file(&self, server: &str, path: &str) -> Result<(File, u64), ServerError> {
        let target = self.existing(server, path).await?;
        let metadata = tokio::fs::metadata(&target).await.map_err(failed(path))?;
        if metadata.is_dir() {
            let name = target
                .file_name()
                .map(|name| name.to_string_lossy().into_owned());
            let (Some(base), Some(name)) = (target.parent(), name) else {
                return Err(ServerError::OutsideServer(PathBuf::from(path)));
            };
            return self.zip(base, vec![name]).await;
        }
        let file = File::open(&target).await.map_err(failed(path))?;
        Ok((file, metadata.len()))
    }

    #[tracing::instrument(skip(self, file))]
    pub async fn write_file(
        &self,
        server: &str,
        path: &str,
        file: impl AsyncRead + Unpin,
    ) -> Result<(), ServerError> {
        let target = self.entry(server, path).await?;
        let name = portable(path, &target)?;
        if tokio::fs::metadata(&target)
            .await
            .is_ok_and(|metadata| metadata.is_dir())
        {
            return Err(ServerError::FileExists(path.to_owned()));
        }
        let received = self.content.receive(&name, file).await?;
        let written = fs::rename(received.path(), &target).await;
        received.discard().await;
        written.map_err(failed(path))?;
        tracing::info!("server file written");
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn create_folder(&self, server: &str, path: &str) -> Result<(), ServerError> {
        let target = self.entry(server, path).await?;
        portable(path, &target)?;
        tokio::fs::create_dir(&target).await.map_err(failed(path))
    }

    #[tracing::instrument(skip(self))]
    pub async fn move_file(&self, server: &str, path: &str, to: &str) -> Result<(), ServerError> {
        let source = self.entry(server, path).await?;
        let target = self.entry(server, to).await?;
        portable(to, &target)?;
        let recased = cfg!(windows) && path.eq_ignore_ascii_case(to);
        if !recased && tokio::fs::symlink_metadata(&target).await.is_ok() {
            return Err(ServerError::FileExists(to.to_owned()));
        }
        fs::rename(&source, &target).await.map_err(failed(path))?;
        tracing::info!("server file moved");
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_file(&self, server: &str, path: &str) -> Result<(), ServerError> {
        let target = self.entry(server, path).await?;
        let trash = self.content.staging(REMOVED);
        tokio::fs::create_dir_all(&trash)
            .await
            .map_err(ServerError::io(&trash))?;
        let removed = fs::rename(&target, &trash.join(REMOVED)).await;
        fs::discard(&trash).await;
        removed.map_err(failed(path))?;
        tracing::info!("server file removed");
        Ok(())
    }

    pub(super) async fn zip(
        &self,
        base: &Path,
        names: Vec<String>,
    ) -> Result<(File, u64), ServerError> {
        let (base, part) = (base.to_path_buf(), self.content.staging("download"));
        fs::blocking(move || {
            let failed = |error| ServerError::io(&part)(error);
            if let Some(parent) = part.parent() {
                std::fs::create_dir_all(parent).map_err(failed)?;
            }
            let file = std::fs::File::options()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&part)
                .map_err(failed)?;
            let dirs: Vec<PathBuf> = names.iter().map(|name| base.join(name)).collect();
            let zipped = archive(&base, &dirs, file, &mut |_, _| Ok(()));
            std::fs::remove_file(&part).map_err(failed)?;
            let Archived { mut file, skipped } = zipped.map_err(failed)?;
            if !skipped.is_empty() {
                return Err(ContentError::Unarchived(skipped).into());
            }
            file.rewind().map_err(failed)?;
            let size = file.metadata().map_err(failed)?.len();
            Ok((File::from_std(file), size))
        })
        .await
    }

    async fn existing(&self, server: &str, path: &str) -> Result<PathBuf, ServerError> {
        let root = self.dir(self.find(server).await?.id);
        if path.is_empty() {
            return Ok(root);
        }
        let target = root.join(relative(path)?);
        ensure_inside(&root, &target).await?;
        Ok(target)
    }

    async fn entry(&self, server: &str, path: &str) -> Result<PathBuf, ServerError> {
        let root = self.dir(self.find(server).await?.id);
        let target = root.join(relative(path)?);
        ensure_inside(&root, target.parent().unwrap_or(&root)).await?;
        Ok(target)
    }
}

pub(super) fn relative(path: &str) -> Result<PathBuf, ServerError> {
    fs::contained(Path::new(path)).ok_or_else(|| ServerError::OutsideServer(PathBuf::from(path)))
}

pub(super) async fn ensure_inside(root: &Path, path: &Path) -> Result<(), ServerError> {
    if fs::is_inside(root, path)
        .await
        .map_err(ServerError::io(path))?
    {
        Ok(())
    } else {
        let shown = path.strip_prefix(root).unwrap_or(path);
        Err(ServerError::OutsideServer(shown.to_path_buf()))
    }
}

fn portable(path: &str, target: &Path) -> Result<String, ServerError> {
    target
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| fs::is_portable(name))
        .map(str::to_owned)
        .ok_or_else(|| ServerError::InvalidFileName(path.to_owned()))
}

fn failed(path: &str) -> impl FnOnce(io::Error) -> ServerError {
    move |error| match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => {
            ServerError::FileNotFound(path.to_owned())
        }
        ErrorKind::AlreadyExists => ServerError::FileExists(path.to_owned()),
        _ => ServerError::io(Path::new(path))(error),
    }
}
