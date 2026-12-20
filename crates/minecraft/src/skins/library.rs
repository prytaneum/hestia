use std::path::PathBuf;

use async_trait::async_trait;
use chrono::Utc;
use db::minecraft::MinecraftSkin;
use db::{Database, Repository};

use super::source::{SkinSource, SourceSkin};
use super::{SkinError, Texture, Variant};
use crate::core::fs;

pub(super) struct Library {
    db: Database,
    root: PathBuf,
}

impl Library {
    pub(super) fn new(db: Database, root: PathBuf) -> Self {
        Self { db, root }
    }

    pub(super) async fn save(
        &self,
        key: &str,
        name: &str,
        variant: Variant,
        png: &[u8],
    ) -> Result<(), SkinError> {
        let path = self.path(key)?;
        fs::write_atomic(&path, png)
            .await
            .map_err(SkinError::io(&path))?;
        self.db
            .minecraft_skins()
            .upsert(&MinecraftSkin {
                key: key.to_owned(),
                name: name.trim().to_owned(),
                variant: variant.to_string(),
                added_at: Utc::now(),
            })
            .await?;
        tracing::info!(key, "skin saved to the library");
        Ok(())
    }

    pub(super) async fn update(
        &self,
        key: &str,
        name: &str,
        variant: Variant,
    ) -> Result<(), SkinError> {
        let skins = self.db.minecraft_skins();
        let row = skins
            .get(&key.to_owned())
            .await?
            .ok_or_else(|| SkinError::NotFound(key.to_owned()))?;
        skins
            .update(&MinecraftSkin {
                name: name.trim().to_owned(),
                variant: variant.to_string(),
                ..row
            })
            .await?;
        Ok(())
    }

    pub(super) async fn remove(&self, key: &str) -> Result<(), SkinError> {
        let path = self.path(key)?;
        if !self.db.minecraft_skins().delete(&key.to_owned()).await? {
            return Err(SkinError::NotFound(key.to_owned()));
        }
        if let Err(error) = tokio::fs::remove_file(&path).await {
            tracing::warn!(path = %path.display(), %error, "failed to remove skin texture");
        }
        tracing::info!(key, "skin removed from the library");
        Ok(())
    }

    fn path(&self, key: &str) -> Result<PathBuf, SkinError> {
        if fs::is_single(key) {
            Ok(self.root.join(format!("{key}.png")))
        } else {
            Err(SkinError::NotFound(key.to_owned()))
        }
    }
}

#[async_trait]
impl SkinSource for Library {
    fn id(&self) -> &'static str {
        "library"
    }

    async fn skins(&self) -> Result<Vec<SourceSkin>, SkinError> {
        let mut skins = Vec::new();
        for row in self.db.minecraft_skins().all().await? {
            let path = self.path(&row.key)?;
            match tokio::fs::read(&path).await {
                Ok(png) => skins.push(SourceSkin {
                    key: row.key,
                    name: row.name,
                    variant: row.variant.parse().unwrap_or(Variant::Classic),
                    texture: Texture::Png(png),
                }),
                Err(error) => {
                    tracing::warn!(path = %path.display(), %error, "skipping unreadable skin");
                }
            }
        }
        Ok(skins)
    }
}
