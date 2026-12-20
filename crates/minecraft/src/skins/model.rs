use serde::{Deserialize, Serialize};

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
)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
pub enum Variant {
    #[serde(alias = "CLASSIC")]
    Classic,
    #[serde(alias = "SLIM")]
    Slim,
}

#[derive(Debug, Clone, Serialize)]
pub struct Skin {
    pub key: String,
    pub name: String,
    pub variant: Variant,
    pub texture: Texture,
    pub source: &'static str,
    pub equipped: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Cape {
    pub id: String,
    pub name: String,
    pub texture: String,
    pub equipped: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Wardrobe {
    pub skins: Vec<Skin>,
    pub capes: Vec<Cape>,
}
