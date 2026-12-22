use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::protocol::Socket;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct WatchStats {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Stats {
    pub time: DateTime<Utc>,
    pub machine: MachineStats,
    pub servers: Vec<ServerStats>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct MachineStats {
    pub cpu: f32,
    pub cores: u16,
    pub memory: Capacity,
    pub disk: Option<Capacity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct Capacity {
    pub used: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ServerStats {
    pub id: Uuid,
    pub name: String,
    pub usage: Option<ServerUsage>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ServerUsage {
    pub cpu: f32,
    pub memory: u64,
    pub memory_max: Option<u64>,
    pub block_read: u64,
    pub block_written: u64,
}

impl Socket for WatchStats {
    const PATH: &'static str = "/v1/stats";
    type Request = ();
    type Event = Stats;
}
