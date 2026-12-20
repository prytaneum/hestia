use async_trait::async_trait;

use super::{SkinError, Texture, Variant};

pub(super) struct SourceSkin {
    pub key: String,
    pub name: String,
    pub variant: Variant,
    pub texture: Texture,
}

#[async_trait]
pub(super) trait SkinSource: Send + Sync {
    fn id(&self) -> &'static str;

    async fn skins(&self) -> Result<Vec<SourceSkin>, SkinError>;
}
