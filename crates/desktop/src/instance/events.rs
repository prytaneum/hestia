use minecraft::instance::LogLine;
use minecraft::process::Usage;
use serde::Serialize;
use uuid::Uuid;

pub const STATUS_EVENT: &str = "instance:status";
pub const LOG_EVENT: &str = "instance:log";
pub const USAGE_EVENT: &str = "instance:usage";

#[derive(Debug, Clone, Serialize)]
pub struct LogEvent {
    pub id: Uuid,
    pub lines: Vec<LogLine>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UsageEvent {
    pub id: Uuid,
    pub usage: Usage,
}

#[derive(Debug, Clone, Copy)]
#[expect(dead_code, reason = "consumed by presence integrations")]
pub enum ProcessEvent {
    Started { id: Uuid },
    Exited { id: Uuid, code: Option<i32> },
}
