use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::Texture;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
    TS,
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
#[ts(rename = "SkinVariant")]
pub enum Variant {
    #[serde(alias = "CLASSIC")]
    Classic,
    #[serde(alias = "SLIM")]
    Slim,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct Skin {
    pub key: String,
    pub name: String,
    pub variant: Variant,
    #[ts(type = "string")]
    pub texture: Texture,
    pub source: &'static str,
    pub equipped: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct Cape {
    pub id: String,
    pub name: String,
    pub texture: String,
    pub equipped: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct Wardrobe {
    pub skins: Vec<Skin>,
    pub capes: Vec<Cape>,
}
