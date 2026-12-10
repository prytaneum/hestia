//! Remote and packaged images, handed to the webview base64-encoded.

use anyhow::Result;
use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use proto::image::ImageFetchResult;

use crate::engine::Engine;
use crate::net::image::{Image, ImageProxy};

impl Engine {
    /// A non-empty `source` must name a registered content source, whose
    /// plugin's hosts then bound the fetch.
    pub async fn fetch_image(&self, url: &str, source: &str) -> Result<ImageFetchResult> {
        let hosted = match source.is_empty() {
            true => None,
            false => self.content.image_policy(source)?,
        };
        Ok(encoded(self.images.fetch(url, hosted.as_deref()).await?))
    }

    /// An image a plugin's UI draws, fetched only from the hosts `granted` names.
    pub async fn fetch_granted_image(
        &self,
        url: &str,
        granted: &kernel::vetting::Policy,
    ) -> Result<ImageFetchResult> {
        Ok(encoded(self.images.fetch_granted(url, granted).await?))
    }

    /// A file a plugin ships, if it is an image.
    pub fn packaged_image(&self, bytes: Vec<u8>) -> Result<ImageFetchResult> {
        Ok(encoded(ImageProxy::packaged(bytes)?))
    }

    /// A repository listing's icon, as [`ImageProxy::fetch_listed`] serves it.
    pub async fn fetch_listed_image(&self, icon: &kernel::ListedFile) -> Result<ImageFetchResult> {
        Ok(encoded(self.images.fetch_listed(icon).await?))
    }
}

fn encoded(image: Image) -> ImageFetchResult {
    ImageFetchResult {
        mime: image.mime,
        bytes: STANDARD.encode(image.bytes),
    }
}
