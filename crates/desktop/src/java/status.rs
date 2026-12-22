use common::error::ErrorPayload;
use minecraft::java::{Runtime, RuntimeId};
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum InstallStatus {
    Running { done: u64, total: u64 },
    Completed { runtime: Runtime },
    Failed { error: ErrorPayload },
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct InstallEvent {
    pub id: RuntimeId,
    #[serde(flatten)]
    pub status: InstallStatus,
}
