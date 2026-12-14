use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

use super::Resolution;
use crate::instance::LoaderKind;
use crate::java::RuntimeId;

#[derive(Debug, Clone, Serialize)]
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
}
