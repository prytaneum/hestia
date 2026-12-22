use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::protocol::Socket;
use crate::servers::ServerStatus;

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct WatchEvents {}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Status(StatusEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusEvent {
    pub id: Uuid,
    #[serde(flatten)]
    pub status: ServerStatus,
}

impl Socket for WatchEvents {
    const PATH: &'static str = "/v1/events";
    type Request = ();
    type Event = Event;

    fn path(&self) -> String {
        Self::PATH.to_owned()
    }
}
