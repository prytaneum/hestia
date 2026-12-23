use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::skins::Variant;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct PlayerProfile {
    #[serde(rename(deserialize = "id"))]
    pub uuid: Uuid,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct PlayerLook {
    pub variant: Variant,
    pub texture: String,
    pub cape: Option<String>,
}
