use serde::{Deserialize, Serialize};

use crate::content::InstallRequest;
use crate::launch::client::Resolution;
use crate::loader::LoaderKind;

pub(crate) const FORMAT: u32 = 1;
pub(crate) const MANIFEST: &str = "hestia.json";
pub(crate) const ICON: &str = "icon.png";
pub(crate) const FILES: &str = "minecraft";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HestiaManifest {
    pub format: u32,
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
    pub icon: Option<ManifestIcon>,
    pub pack: Option<InstallRequest>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum ManifestIcon {
    Generated { background: String, symbol: String },
    Image,
}
