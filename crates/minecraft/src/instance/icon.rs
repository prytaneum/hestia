use std::path::Path;
use ts_rs::TS;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Instance, InstanceError, Instances};
use crate::core::fs;

const DATA_URL: &str = "data:image/png;base64,";
const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
const MAX_BYTES: usize = 4 * 1024 * 1024;
const MAX_SOURCE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InstanceIcon {
    Generated { background: String, symbol: String },
    Image { key: Uuid },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum IconChoice {
    Generated { background: String, symbol: String },
    Image { png: String },
}

impl InstanceIcon {
    pub(crate) fn to_json(&self) -> Result<String, InstanceError> {
        serde_json::to_string(self).map_err(|error| InstanceError::Internal(error.to_string()))
    }
}

impl Instances {
    #[tracing::instrument(skip(self, choice))]
    pub async fn set_icon(
        &self,
        id: Uuid,
        choice: Option<IconChoice>,
    ) -> Result<Instance, InstanceError> {
        let current = self.get(id).await?;
        let icon = match choice {
            Some(choice) => Some(self.store_icon(id, choice).await?),
            None => None,
        };
        let json = icon.as_ref().map(InstanceIcon::to_json).transpose()?;
        self.db.instances().set_icon(id, json.as_deref()).await?;
        if let Some(InstanceIcon::Image { key }) = current.icon {
            let path = self.paths.icon(id, key);
            if let Err(error) = tokio::fs::remove_file(&path).await {
                tracing::warn!(path = %path.display(), %error, "failed to remove previous icon");
            }
        }
        tracing::info!("instance icon changed");
        Ok(Instance { icon, ..current })
    }

    pub async fn icon_image(&self, id: Uuid) -> Result<Option<String>, InstanceError> {
        let Some(InstanceIcon::Image { key }) = self.get(id).await?.icon else {
            return Ok(None);
        };
        let path = self.paths.icon(id, key);
        let png = tokio::fs::read(&path)
            .await
            .map_err(InstanceError::io(&path))?;
        Ok(Some(format!("{DATA_URL}{}", STANDARD.encode(png))))
    }

    pub async fn read_icon(&self, path: &Path) -> Result<String, InstanceError> {
        let metadata = tokio::fs::metadata(path)
            .await
            .map_err(InstanceError::io(path))?;
        if !metadata.is_file() || metadata.len() > MAX_SOURCE_BYTES {
            return Err(InstanceError::InvalidIcon);
        }
        let bytes = tokio::fs::read(path)
            .await
            .map_err(InstanceError::io(path))?;
        let mime = mime(&bytes).ok_or(InstanceError::InvalidIcon)?;
        Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
    }

    pub(super) async fn store_icon(
        &self,
        id: Uuid,
        choice: IconChoice,
    ) -> Result<InstanceIcon, InstanceError> {
        match choice {
            IconChoice::Generated { background, symbol } => {
                Ok(InstanceIcon::Generated { background, symbol })
            }
            IconChoice::Image { png } => {
                let png = decode(&png).ok_or(InstanceError::InvalidIcon)?;
                let key = Uuid::new_v4();
                let path = self.paths.icon(id, key);
                fs::write_atomic(&path, &png)
                    .await
                    .map_err(InstanceError::io(&path))?;
                Ok(InstanceIcon::Image { key })
            }
        }
    }
}

fn mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(PNG_SIGNATURE) {
        Some("image/png")
    } else if bytes.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if bytes.starts_with(b"GIF8") {
        Some("image/gif")
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else {
        None
    }
}

fn decode(data_url: &str) -> Option<Vec<u8>> {
    let png = STANDARD.decode(data_url.strip_prefix(DATA_URL)?).ok()?;
    (png.starts_with(PNG_SIGNATURE) && png.len() <= MAX_BYTES).then_some(png)
}

pub(crate) fn png_choice(bytes: &[u8]) -> Option<IconChoice> {
    (bytes.starts_with(PNG_SIGNATURE) && bytes.len() <= MAX_BYTES).then(|| IconChoice::Image {
        png: format!("{DATA_URL}{}", STANDARD.encode(bytes)),
    })
}

pub(crate) async fn read_png(path: &Path) -> Option<IconChoice> {
    let limit = u64::try_from(MAX_BYTES).ok()?;
    png_choice(&fs::read_limited(path, limit).await.ok()??)
}
