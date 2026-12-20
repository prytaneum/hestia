use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use uuid::Uuid;

use super::Screenshot;
use crate::core::fs;
use crate::instance::{InstanceError, Instances};

const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg"];

impl Instances {
    pub async fn screenshots(&self, id: Option<Uuid>) -> Result<Vec<Screenshot>, InstanceError> {
        let ids = match id {
            Some(id) => vec![self.get(id).await?.id],
            None => self
                .list()
                .await?
                .into_iter()
                .map(|instance| instance.id)
                .collect(),
        };
        let mut taken = Vec::new();
        for id in ids {
            let dir = self.paths.screenshots(id);
            match scan(id, &dir).await {
                Ok(found) => taken.extend(found),
                Err(error) => {
                    tracing::warn!(dir = %dir.display(), %error, "failed to read screenshots");
                }
            }
        }
        taken.sort_by(|a, b| {
            b.taken_at
                .cmp(&a.taken_at)
                .then_with(|| b.file_name.cmp(&a.file_name))
        });
        Ok(taken)
    }

    pub async fn screenshot_path(
        &self,
        id: Uuid,
        file_name: &str,
    ) -> Result<PathBuf, InstanceError> {
        let missing = || InstanceError::ScreenshotNotFound(file_name.to_owned());
        if !fs::is_single(file_name) || !is_image(Path::new(file_name)) {
            return Err(missing());
        }
        let path = self.paths.screenshots(id).join(file_name);
        match tokio::fs::metadata(&path).await {
            Ok(metadata) if metadata.is_file() => Ok(path),
            _ => Err(missing()),
        }
    }

    pub async fn screenshot_bytes(
        &self,
        id: Uuid,
        file_name: &str,
    ) -> Result<Vec<u8>, InstanceError> {
        let path = self.screenshot_path(id, file_name).await?;
        tokio::fs::read(&path)
            .await
            .map_err(InstanceError::io(&path))
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_screenshot(&self, id: Uuid, file_name: &str) -> Result<(), InstanceError> {
        let path = self.screenshot_path(id, file_name).await?;
        self.remove_thumbnail(id, &path).await;
        tokio::fs::remove_file(&path)
            .await
            .map_err(InstanceError::io(&path))?;
        tracing::info!("screenshot removed");
        Ok(())
    }
}

async fn scan(instance_id: Uuid, dir: &Path) -> std::io::Result<Vec<Screenshot>> {
    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    while let Some(entry) = entries.next_entry().await? {
        if !is_image(&entry.path()) {
            continue;
        }
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        let Ok(metadata) = entry.metadata().await else {
            continue;
        };
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        if metadata.is_file() {
            found.push(Screenshot {
                instance_id,
                file_name,
                taken_at: DateTime::<Utc>::from(modified),
                size: metadata.len(),
            });
        }
    }
    Ok(found)
}

fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            EXTENSIONS
                .iter()
                .any(|allowed| extension.eq_ignore_ascii_case(allowed))
        })
}
