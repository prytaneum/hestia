use std::io::{Cursor, ErrorKind};
use std::path::Path;

use db::daemon::ServerRecord;
use image::imageops::FilterType;
use image::{DynamicImage, ImageFormat, ImageReader};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncRead, AsyncReadExt};
use uuid::Uuid;

use super::files::ensure_inside;
use super::provider::IconFile;
use super::stored::encode;
use super::{Server, ServerError, ServerManager};
use crate::core::fs;

const MAX_SOURCE: u64 = 20 * 1024 * 1024;
const MAX_SIZE: u32 = 512;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ServerIcon {
    Generated(IconDesign),
    Image { key: Uuid },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IconDesign {
    pub background: String,
    pub symbol: String,
}

struct Rendered {
    full: Vec<u8>,
    small: Vec<u8>,
}

impl ServerIcon {
    pub(super) fn stored(value: &str) -> Option<Self> {
        serde_json::from_str(value)
            .inspect_err(|error| tracing::warn!(%error, "a stored server icon is not valid"))
            .ok()
    }
}

impl ServerManager {
    pub async fn icon_image(&self, server: &str) -> Result<Option<Vec<u8>>, ServerError> {
        let record = self.find(server).await?;
        Ok(self.db.servers().icon_image(&record.id).await?)
    }

    #[tracing::instrument(skip(self, design, image))]
    pub async fn set_icon(
        &self,
        server: &str,
        design: Option<IconDesign>,
        image: impl AsyncRead + Unpin,
    ) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        let file = self.icon_file(&record)?;
        let mut source = Vec::new();
        image
            .take(MAX_SOURCE + 1)
            .read_to_end(&mut source)
            .await
            .map_err(|_| ServerError::InvalidIcon)?;
        if source.len() as u64 > MAX_SOURCE {
            return Err(ServerError::InvalidIcon);
        }
        let rendered = render(source, file.size).await?;
        let path = self.dir(record.id).join(file.name);
        fs::write_atomic(&path, &rendered.small)
            .await
            .map_err(ServerError::io(&path))?;
        match design {
            Some(design) => {
                self.store_icon(record.id, &ServerIcon::Generated(design), None)
                    .await?;
            }
            None => self.store_image(record.id, &rendered.full).await?,
        }
        tracing::info!("server icon changed");
        Ok(self.describe(self.record(record.id).await?))
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_icon(&self, server: &str) -> Result<Server, ServerError> {
        let record = self.find(server).await?;
        let path = self.dir(record.id).join(self.icon_file(&record)?.name);
        match tokio::fs::remove_file(&path).await {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(ServerError::io(&path)(error));
            }
            _ => {}
        }
        {
            let _guard = self.editing.lock().await;
            self.db.servers().set_icon(&record.id, None, None).await?;
        }
        tracing::info!("server icon removed");
        Ok(self.describe(self.record(record.id).await?))
    }

    pub(super) async fn adopt_icon(&self, record: &ServerRecord) {
        if record.icon.is_some() {
            return;
        }
        let adopted = async {
            let Some(source) = self.icon_source(record).await? else {
                return Ok(());
            };
            let rendered = render(source, self.icon_file(record)?.size).await?;
            self.store_image(record.id, &rendered.full).await
        }
        .await;
        if let Err(error) = adopted {
            tracing::warn!(%error, "the icon in the server's folder is not used");
        }
    }

    pub(super) fn chosen_icon(&self, record: &ServerRecord) -> Option<&'static str> {
        record.icon.as_ref()?;
        Some(self.icon_file(record).ok()?.name)
    }

    pub(super) async fn keep_icon(&self, record: &ServerRecord, restored: &Path) {
        let Some(name) = self.chosen_icon(record) else {
            return;
        };
        let kept = async {
            let Some(icon) = self.icon_source(record).await? else {
                return Ok(());
            };
            let path = restored.join(name);
            fs::write_atomic(&path, &icon)
                .await
                .map_err(ServerError::io(&path))
        }
        .await;
        if let Err(error) = kept {
            tracing::warn!(%error, "the server's icon file is the one from the backup");
        }
    }

    pub(super) async fn copy_icon(
        &self,
        source: &ServerRecord,
        id: Uuid,
    ) -> Result<(), ServerError> {
        let servers = self.db.servers();
        let image = servers.icon_image(&source.id).await?;
        let _guard = self.editing.lock().await;
        servers
            .set_icon(&id, source.icon.as_deref(), image.as_deref())
            .await?;
        Ok(())
    }

    async fn icon_source(&self, record: &ServerRecord) -> Result<Option<Vec<u8>>, ServerError> {
        let Ok(file) = self.icon_file(record) else {
            return Ok(None);
        };
        let root = self.dir(record.id);
        let path = root.join(file.name);
        ensure_inside(&root, &path).await?;
        fs::read_limited(&path, MAX_SOURCE)
            .await
            .map_err(ServerError::io(&path))
    }

    async fn store_image(&self, id: Uuid, image: &[u8]) -> Result<(), ServerError> {
        let key = Uuid::new_v4();
        self.store_icon(id, &ServerIcon::Image { key }, Some(image))
            .await
    }

    async fn store_icon(
        &self,
        id: Uuid,
        icon: &ServerIcon,
        image: Option<&[u8]>,
    ) -> Result<(), ServerError> {
        let icon = encode(icon)?;
        let _guard = self.editing.lock().await;
        self.db.servers().set_icon(&id, Some(&icon), image).await?;
        Ok(())
    }

    fn icon_file(&self, record: &ServerRecord) -> Result<IconFile, ServerError> {
        let profile = self.providers.get(&record.software)?.profile();
        profile.icon.ok_or(ServerError::NoIcon(profile.name))
    }
}

async fn render(source: Vec<u8>, size: u32) -> Result<Rendered, ServerError> {
    fs::blocking(move || {
        let image = ImageReader::new(Cursor::new(source))
            .with_guessed_format()
            .ok()?
            .decode()
            .ok()?;
        let side = image.width().min(image.height());
        let square = image.crop_imm(
            (image.width() - side) / 2,
            (image.height() - side) / 2,
            side,
            side,
        );
        Some(Rendered {
            full: png(&scaled(&square, side.min(MAX_SIZE)))?,
            small: png(&scaled(&square, size))?,
        })
    })
    .await
    .ok_or(ServerError::InvalidIcon)
}

fn scaled(image: &DynamicImage, size: u32) -> DynamicImage {
    if image.width() == size {
        image.clone()
    } else {
        image.resize_exact(size, size, FilterType::Lanczos3)
    }
}

fn png(image: &DynamicImage) -> Option<Vec<u8>> {
    let mut bytes = Cursor::new(Vec::new());
    image
        .to_rgba8()
        .write_to(&mut bytes, ImageFormat::Png)
        .ok()?;
    Some(bytes.into_inner())
}
