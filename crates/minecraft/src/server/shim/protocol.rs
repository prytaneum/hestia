use std::io;
use std::path::PathBuf;

use chrono::Utc;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use uuid::Uuid;

use crate::process::{LaunchSpec, RunningMarker};

#[derive(Debug, Serialize, Deserialize)]
pub struct Order {
    pub spec: LaunchSpec,
    pub ready: Vec<String>,
    pub stop: String,
    pub completes: bool,
    pub record: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Record {
    pub port: u16,
    pub token: Uuid,
    pub stop: String,
    #[serde(default)]
    pub process: Option<RunningMarker>,
    #[serde(default)]
    pub exited_cleanly: Option<bool>,
}

pub type Report = Result<Record, String>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Request {
    Attach(Uuid),
    Input { at: u64, text: String },
    Complete { id: u64, text: String },
    Stop { at: u64 },
    Kill,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Event {
    Attached,
    Ready,
    Output {
        at: u64,
        text: String,
    },
    Input {
        at: u64,
        text: String,
    },
    Suggestions {
        id: u64,
        start: u32,
        values: Vec<String>,
    },
    Exited(Option<i32>),
}

pub fn now() -> u64 {
    u64::try_from(Utc::now().timestamp_millis()).unwrap_or_default()
}

pub async fn send<T: Serialize>(
    writer: &mut (impl AsyncWrite + Unpin),
    message: &T,
) -> io::Result<()> {
    let mut line = serde_json::to_vec(message)?;
    line.push(b'\n');
    writer.write_all(&line).await
}

pub fn decode<T: DeserializeOwned>(line: &str) -> io::Result<T> {
    Ok(serde_json::from_str(line)?)
}
