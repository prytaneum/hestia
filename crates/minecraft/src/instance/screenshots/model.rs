use chrono::{DateTime, Utc};
use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Screenshot {
    pub instance_id: Uuid,
    pub file_name: String,
    pub taken_at: DateTime<Utc>,
    pub size: u64,
}
