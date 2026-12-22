use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

pub const JOINED_EVENT: &str = "multiplayer:joined";

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JoinedEvent {
    pub instance_id: Uuid,
}
