use minecraft::content::Planned;
use serde::Serialize;
use uuid::Uuid;

pub const INSTALL_PROGRESS_EVENT: &str = "content:install-progress";
pub const INSTALL_PLANNED_EVENT: &str = "content:install-planned";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlannedEvent<'a> {
    pub instance_id: Uuid,
    pub project_id: &'a str,
    pub items: &'a [Planned],
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallProgressEvent {
    pub instance_id: Uuid,
    pub project_id: String,
    pub done: u64,
    pub total: u64,
}
