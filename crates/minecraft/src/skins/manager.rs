use std::path::{Path, PathBuf};
use std::sync::Arc;

use common::http::Client;
use db::Database;

use super::defaults::Defaults;
use super::library::Library;
use super::mojang::{Mojang, Profile, ProfileSkin};
use super::source::{SkinSource, SourceSkin};
use super::texture::read_png;
use super::{Skin, SkinError, Texture, TextureFile, Variant, Wardrobe};

pub struct Skins {
    mojang: Mojang,
    library: Arc<Library>,
    sources: Vec<Arc<dyn SkinSource>>,
}

impl Skins {
    pub fn new(db: Database, http: Client, root: PathBuf) -> Self {
        let library = Arc::new(Library::new(db, root));
        Self {
            mojang: Mojang::new(http),
            sources: vec![Arc::new(Defaults), library.clone()],
            library,
        }
    }

    #[tracing::instrument(level = "debug", skip_all)]
    pub async fn wardrobe(&self, token: &str) -> Result<Wardrobe, SkinError> {
        let profile = self.current(token).await?;
        self.assemble(&profile).await
    }

    pub async fn read_texture(&self, path: &Path) -> Result<TextureFile, SkinError> {
        TextureFile::read(path).await
    }

    #[tracing::instrument(skip(self, token))]
    pub async fn add(
        &self,
        token: &str,
        path: &Path,
        name: &str,
        variant: Variant,
    ) -> Result<Wardrobe, SkinError> {
        let png = read_png(path).await?;
        self.current(token).await?;
        let texture = Texture::Png(png.clone());
        let profile = self.mojang.wear(token, &texture, variant).await?;
        let worn = profile.active_skin().ok_or_else(|| {
            SkinError::InvalidResponse("the profile has no active skin".to_owned())
        })?;
        self.library.save(worn.key(), name, variant, &png).await?;
        self.assemble(&profile).await
    }

    #[tracing::instrument(skip(self, token))]
    pub async fn update(
        &self,
        token: &str,
        key: &str,
        name: &str,
        variant: Variant,
    ) -> Result<Wardrobe, SkinError> {
        let mut profile = self.current(token).await?;
        self.library.update(key, name, variant).await?;
        let worn_differently = profile
            .active_skin()
            .is_some_and(|active| active.key() == key && active.variant != variant);
        if worn_differently {
            profile = self.wear(token, key).await?;
        }
        self.assemble(&profile).await
    }

    #[tracing::instrument(skip(self, token))]
    pub async fn equip(&self, token: &str, key: &str) -> Result<Wardrobe, SkinError> {
        self.current(token).await?;
        let profile = self.wear(token, key).await?;
        self.assemble(&profile).await
    }

    pub async fn remove(&self, key: &str) -> Result<(), SkinError> {
        self.library.remove(key).await
    }

    #[tracing::instrument(skip(self, token))]
    pub async fn set_cape(&self, token: &str, cape: Option<&str>) -> Result<Wardrobe, SkinError> {
        let profile = self.mojang.set_cape(token, cape).await?;
        self.assemble(&profile).await
    }

    async fn current(&self, token: &str) -> Result<Profile, SkinError> {
        let profile = self.mojang.profile(token).await?;
        if let Some(active) = profile.active_skin()
            && let Err(error) = self.keep(active).await
        {
            tracing::warn!(key = active.key(), %error, "failed to save the equipped skin");
        }
        Ok(profile)
    }

    async fn keep(&self, skin: &ProfileSkin) -> Result<(), SkinError> {
        if self.find(skin.key()).await?.is_some() {
            return Ok(());
        }
        let png = self.mojang.texture(skin).await?;
        self.library.save(skin.key(), "", skin.variant, &png).await
    }

    async fn wear(&self, token: &str, key: &str) -> Result<Profile, SkinError> {
        let skin = self
            .find(key)
            .await?
            .ok_or_else(|| SkinError::NotFound(key.to_owned()))?;
        self.mojang.wear(token, &skin.texture, skin.variant).await
    }

    async fn find(&self, key: &str) -> Result<Option<SourceSkin>, SkinError> {
        for source in &self.sources {
            let skins = source.skins().await?;
            if let Some(skin) = skins.into_iter().find(|skin| skin.key == key) {
                return Ok(Some(skin));
            }
        }
        Ok(None)
    }

    async fn assemble(&self, profile: &Profile) -> Result<Wardrobe, SkinError> {
        let mut skins = Vec::new();
        for source in &self.sources {
            for skin in source.skins().await? {
                let worn = profile
                    .active_skin()
                    .filter(|active| active.key() == skin.key);
                skins.push(Skin {
                    variant: worn.map_or(skin.variant, |worn| worn.variant),
                    equipped: worn.is_some(),
                    key: skin.key,
                    name: skin.name,
                    texture: skin.texture,
                    source: source.id(),
                });
            }
        }
        Ok(Wardrobe {
            skins,
            capes: profile.capes(),
        })
    }
}
