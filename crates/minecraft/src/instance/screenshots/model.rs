use chrono::{DateTime, Utc};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Screenshot {
    pub instance_id: Uuid,
    pub file_name: String,
    pub taken_at: DateTime<Utc>,
    pub size: u64,
}
