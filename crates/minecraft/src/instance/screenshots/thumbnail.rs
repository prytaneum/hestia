use std::io::{Cursor, ErrorKind};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use image::codecs::jpeg::JpegEncoder;
use uuid::Uuid;

use crate::core::fs;
use crate::instance::{InstanceError, Instances};

const MAX_WIDTH: u32 = 640;
const MAX_HEIGHT: u32 = 360;
const QUALITY: u8 = 80;

impl Instances {
    pub async fn screenshot_thumbnail(
        &self,
        id: Uuid,
        file_name: &str,
    ) -> Result<Vec<u8>, InstanceError> {
        let path = self.screenshot_path(id, file_name).await?;
        let cached = self.thumbnail_path(id, &path).await?;
        if let Ok(bytes) = tokio::fs::read(&cached).await {
            return Ok(bytes);
        }
        let bytes = self
            .decode(&path, |image| {
                let mut bytes = Cursor::new(Vec::new());
                let small = image.thumbnail(MAX_WIDTH, MAX_HEIGHT).into_rgb8();
                small.write_with_encoder(JpegEncoder::new_with_quality(&mut bytes, QUALITY))?;
                Ok(bytes.into_inner())
            })
            .await?;
        if let Err(error) = fs::write_atomic(&cached, &bytes).await {
            tracing::warn!(path = %cached.display(), %error, "failed to cache thumbnail");
        }
        Ok(bytes)
    }

    pub(super) async fn remove_thumbnail(&self, id: Uuid, source: &Path) {
        let Ok(path) = self.thumbnail_path(id, source).await else {
            return;
        };
        if let Err(error) = tokio::fs::remove_file(&path).await
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!(path = %path.display(), %error, "failed to remove thumbnail");
        }
    }

    async fn thumbnail_path(&self, id: Uuid, source: &Path) -> Result<PathBuf, InstanceError> {
        let modified = tokio::fs::metadata(source)
            .await
            .and_then(|metadata| metadata.modified())
            .map_err(InstanceError::io(source))?
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let name = source
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        Ok(self
            .paths
            .instance_thumbnails(id)
            .join(format!("{name}.{modified}.jpg")))
    }
}
