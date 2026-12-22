use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::ContentError;
use super::files::base_name;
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

impl ContentKind {
    pub(crate) fn accepts(self, name: &str, is_dir: bool) -> bool {
        let extension = Path::new(base_name(name))
            .extension()
            .and_then(|extension| extension.to_str())
            .map(str::to_ascii_lowercase);
        match self {
            Self::Mod => !is_dir && extension.as_deref() == Some("jar"),
            Self::ResourcePack | Self::ShaderPack | Self::DataPack => {
                is_dir || extension.as_deref() == Some("zip")
            }
            Self::World | Self::Modpack => false,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Folder {
    pub kind: ContentKind,
    #[serde(default)]
    pub world: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Location {
    pub kind: ContentKind,
    pub dir: PathBuf,
}

impl Folder {
    pub async fn resolve(&self, root: &Path) -> Result<Location, ContentError> {
        let dir = match self.kind {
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
        };
        Ok(Location {
            kind: self.kind,
            dir,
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
