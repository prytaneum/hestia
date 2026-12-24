use std::path::{Path, PathBuf};
use ts_rs::TS;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::ContentError;
use super::files::base_name;
use super::worlds::{existing_world, saves};
use crate::core::fs;

pub(crate) const DATA_PACKS: &str = "datapacks";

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
    TS,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ContentKind {
    Mod,
    Plugin,
    ResourcePack,
    ShaderPack,
    DataPack,
    World,
    Modpack,
}

impl ContentKind {
    pub(crate) fn needs_loader(self) -> bool {
        matches!(self, Self::Mod | Self::Plugin)
    }

    pub(crate) fn accepts(self, name: &str, is_dir: bool) -> bool {
        let extension = Path::new(base_name(name))
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        match self {
            Self::Mod | Self::Plugin => !is_dir && extension.as_deref() == Some("jar"),
            Self::ResourcePack | Self::ShaderPack | Self::DataPack => {
                is_dir || extension.as_deref() == Some("zip")
            }
            Self::World | Self::Modpack => false,
        }
    }
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub kind: ContentKind,
    #[serde(default)]
    #[ts(optional)]
    pub world: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Location {
    pub owner: Uuid,
    pub kind: ContentKind,
    pub dir: PathBuf,
}

impl Folder {
    pub async fn resolve(&self, owner: Uuid, root: &Path) -> Result<Location, ContentError> {
        Ok(Location {
            owner,
            kind: self.kind,
            dir: self.dir(root).await?,
        })
    }

    pub(crate) async fn dir(&self, root: &Path) -> Result<PathBuf, ContentError> {
        Ok(match self.kind {
            ContentKind::Mod => root.join("mods"),
            ContentKind::Plugin => root.join("plugins"),
            ContentKind::ResourcePack => root.join("resourcepacks"),
            ContentKind::ShaderPack => root.join("shaderpacks"),
            ContentKind::World => saves(root),
            ContentKind::DataPack => {
                let world = self.world.as_deref().ok_or(ContentError::WorldRequired)?;
                existing_world(root, world).await?.join(DATA_PACKS)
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
