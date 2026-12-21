use serde::Serialize;
use uuid::Uuid;

pub const JOINED_EVENT: &str = "multiplayer:joined";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinedEvent {
    pub instance_id: Uuid,
}
