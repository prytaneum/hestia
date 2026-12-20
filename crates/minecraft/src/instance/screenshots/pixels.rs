use std::path::Path;

use image::{DynamicImage, ImageReader};
use uuid::Uuid;

use crate::instance::{InstanceError, Instances};

pub struct ScreenshotPixels {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

impl Instances {
    pub async fn screenshot_pixels(
        &self,
        id: Uuid,
        file_name: &str,
    ) -> Result<ScreenshotPixels, InstanceError> {
        let path = self.screenshot_path(id, file_name).await?;
        self.decode(&path, |image| {
            let image = image.into_rgba8();
            Ok(ScreenshotPixels {
                width: image.width(),
                height: image.height(),
                rgba: image.into_raw(),
            })
        })
        .await
    }

    pub(super) async fn decode<T: Send + 'static>(
        &self,
        path: &Path,
        then: impl FnOnce(DynamicImage) -> image::ImageResult<T> + Send + 'static,
    ) -> Result<T, InstanceError> {
        let _permit = self
            .decoding
            .acquire()
            .await
            .map_err(|error| InstanceError::Internal(error.to_string()))?;
        let source = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            let image = ImageReader::open(&source)?
                .with_guessed_format()?
                .decode()?;
            then(image)
        })
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(|source| InstanceError::InvalidScreenshot {
            name: path
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
            source,
        })
    }
}
