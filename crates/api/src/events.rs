use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::protocol::Socket;
use crate::servers::ServerStatus;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct WatchEvents {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Event {
    Status(StatusEvent),
    InstallPlanned(InstallPlannedEvent),
    InstallProgress(InstallProgressEvent),
    Backups(ServerChangedEvent),
    Tasks(ServerChangedEvent),
    Players(ServerChangedEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ServerChangedEvent {
    pub id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct StatusEvent {
    pub id: Uuid,
    #[serde(flatten)]
    pub status: ServerStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlannedEvent {
    pub id: Uuid,
    pub project_id: String,
    pub items: Vec<PlannedContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlannedContent {
    pub project_id: String,
    pub title: String,
    pub icon_url: Option<String>,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgressEvent {
    pub id: Uuid,
    pub project_id: String,
    pub done: u64,
    pub total: u64,
}

impl Socket for WatchEvents {
    const PATH: &'static str = "/v1/events";
    type Request = ();
    type Event = Event;
}
