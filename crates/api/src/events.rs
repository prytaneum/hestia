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
    InstallPlanned(InstallPlannedEvent),
    InstallProgress(InstallProgressEvent),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusEvent {
    pub id: Uuid,
    #[serde(flatten)]
    pub status: ServerStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlannedEvent {
    pub id: Uuid,
    pub project_id: String,
    pub items: Vec<PlannedContent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedContent {
    pub project_id: String,
    pub title: String,
    pub icon_url: Option<String>,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

    fn path(&self) -> String {
        Self::PATH.to_owned()
    }
}
