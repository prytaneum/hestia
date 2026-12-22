use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use super::{IconChoice, InstanceIcon};
use crate::java::RuntimeId;
use crate::launch::client::Resolution;
use crate::loader::LoaderKind;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    pub id: Uuid,
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub java_runtime: Option<RuntimeId>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
    pub created_at: DateTime<Utc>,
    pub last_played_at: Option<DateTime<Utc>>,
    pub icon: Option<InstanceIcon>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewInstance {
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub icon: Option<IconChoice>,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstanceUpdate {
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub java_runtime: Option<RuntimeId>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
}
