use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ContentError;
use super::worlds::{existing_world, saves};
use crate::core::fs;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::Display,
    strum::IntoStaticStr,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ContentKind {
    Mod,
    ResourcePack,
    ShaderPack,
    DataPack,
    World,
    Modpack,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub kind: ContentKind,
    #[serde(default)]
    pub world: Option<String>,
}

impl Folder {
    pub(crate) async fn resolve(&self, root: &Path) -> Result<PathBuf, ContentError> {
        Ok(match self.kind {
            ContentKind::Mod => root.join("mods"),
            ContentKind::ResourcePack => root.join("resourcepacks"),
            ContentKind::ShaderPack => root.join("shaderpacks"),
            ContentKind::World => saves(root),
            ContentKind::DataPack => {
                let world = self.world.as_deref().ok_or(ContentError::WorldRequired)?;
                existing_world(root, world).await?.join("datapacks")
            }
            ContentKind::Modpack => {
                return Err(ContentError::Internal(
                    "modpacks are not stored in a folder".into(),
                ));
            }
        })
    }
}

pub(crate) fn entry(dir: &Path, name: &str) -> Result<PathBuf, ContentError> {
    if fs::is_single(name) {
        Ok(dir.join(name))
    } else {
        Err(ContentError::InvalidName(name.to_owned()))
    }
}
