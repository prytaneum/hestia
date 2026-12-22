use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ResourcePackPolicy {
    Prompt,
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SavedServer {
    pub name: String,
    pub address: String,
    pub icon: Option<String>,
    pub resource_packs: ResourcePackPolicy,
    pub last_joined: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewServer {
    pub name: String,
    pub address: String,
    pub resource_packs: ResourcePackPolicy,
}
