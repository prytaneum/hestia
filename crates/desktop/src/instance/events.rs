use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use minecraft::instance::{Exported, Place};
use minecraft::process::{LogLine, Usage};
use serde::Serialize;
use ts_rs::TS;
use uuid::Uuid;

pub const STATUS_EVENT: &str = "instance:status";
pub const LOG_EVENT: &str = "instance:log";
pub const USAGE_EVENT: &str = "instance:usage";
pub const PACK_LINK_FAILED_EVENT: &str = "instance:pack-link-failed";
pub const EXPORTED_EVENT: &str = "instance:exported";

#[derive(Debug, Clone, Serialize, TS)]
pub struct LogEvent {
    pub id: Uuid,
    pub lines: Vec<LogLine>,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct UsageEvent {
    pub id: Uuid,
    pub usage: Usage,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct PackLinkFailedEvent {
    pub id: Uuid,
    pub error: ErrorPayload,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct ExportedEvent {
    pub id: Uuid,
    #[serde(flatten)]
    pub exported: Exported,
}

#[derive(Debug, Clone, Copy)]
pub enum ProcessEvent {
    Started {
        id: Uuid,
        since: DateTime<Utc>,
        detectable: bool,
    },
    Moved {
        id: Uuid,
        place: Place,
    },
    Ended,
}
