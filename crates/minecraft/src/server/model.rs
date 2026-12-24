use std::sync::Arc;

use chrono::{DateTime, Utc};
use common::download::Progress;
use common::error::ErrorPayload;
use uuid::Uuid;

use super::shim::Shims;
use super::{JvmToolkit, Ports, ServerIcon};
use crate::content::{Content, ContentKind, InstallRequest, Planned};
use crate::process::RunningMarker;

pub struct ServerToolkit {
    pub jvm: JvmToolkit,
    pub shims: Shims,
    pub content: Arc<Content>,
}

#[derive(Debug, Clone)]
pub struct Server {
    pub id: Uuid,
    pub name: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub ports: Ports,
    pub memory_max: u32,
    pub jvm_args: Vec<String>,
    pub java: Option<u32>,
    pub restart_on_crash: bool,
    pub icon: Option<ServerIcon>,
    pub created_at: DateTime<Utc>,
    pub status: ServerStatus,
}

#[derive(Debug, Clone)]
pub struct ServerProcess {
    pub id: Uuid,
    pub name: String,
    pub process: Option<RunningMarker>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum ServerStatus {
    #[default]
    Stopped,
    Resolving,
    Copying {
        done: u64,
        total: u64,
    },
    Java {
        done: u64,
        total: u64,
    },
    Downloading {
        done: u64,
        total: u64,
    },
    Processing,
    Starting,
    Running,
    Stopping,
    Failed {
        error: ErrorPayload,
    },
}

impl ServerStatus {
    pub fn is_active(&self) -> bool {
        !matches!(self, Self::Stopped | Self::Failed { .. })
    }

    pub fn is_preparing(&self) -> bool {
        matches!(
            self,
            Self::Resolving
                | Self::Copying { .. }
                | Self::Java { .. }
                | Self::Downloading { .. }
                | Self::Processing
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub(super) enum Stage {
    Copying { done: u64, total: u64 },
    Java(Progress),
    Downloading(Progress),
    Processing,
}

impl From<Stage> for ServerStatus {
    fn from(stage: Stage) -> Self {
        match stage {
            Stage::Copying { done, total } => Self::Copying { done, total },
            Stage::Java(progress) => Self::Java {
                done: progress.done_bytes,
                total: progress.total_bytes,
            },
            Stage::Downloading(progress) => Self::Downloading {
                done: progress.done_bytes,
                total: progress.total_bytes,
            },
            Stage::Processing => Self::Processing,
        }
    }
}

#[derive(Debug, Clone)]
pub enum ServerEvent {
    Status {
        id: Uuid,
        status: ServerStatus,
    },
    InstallPlanned {
        id: Uuid,
        project_id: String,
        items: Vec<Planned>,
    },
    InstallProgress {
        id: Uuid,
        project_id: String,
        done: u64,
        total: u64,
    },
    Backups {
        id: Uuid,
    },
    Tasks {
        id: Uuid,
    },
    Players {
        id: Uuid,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogSource {
    Server,
    Command,
    Hestia,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Copy)]
pub struct LogMark {
    pub level: LogLevel,
    pub lead: u32,
}

#[derive(Debug, Clone)]
pub struct LogLine {
    pub position: u64,
    pub source: LogSource,
    pub text: String,
    pub mark: Option<LogMark>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct LogQuery {
    pub after: Option<u64>,
    pub tail: Option<u32>,
    pub wait: bool,
}

#[derive(Debug, Clone)]
pub struct Logs {
    pub status: ServerStatus,
    pub lines: Vec<LogLine>,
    pub next: u64,
}

#[derive(Debug, Clone, Default)]
pub struct Suggestions {
    pub start: u32,
    pub values: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct NewServer {
    pub name: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub ports: Ports,
    pub memory_max: Option<u32>,
    pub jvm_args: Vec<String>,
    pub eula: bool,
}

#[derive(Debug, Clone)]
pub struct NewPackServer {
    pub pack: InstallRequest,
    pub name: String,
    pub ports: Ports,
    pub memory_max: Option<u32>,
    pub eula: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ServerUpdate {
    pub name: Option<String>,
    pub software: Option<String>,
    pub game_version: Option<String>,
    pub software_version: Option<String>,
    pub ports: Ports,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub java: Option<Option<u32>>,
    pub restart_on_crash: Option<bool>,
}

pub struct Software {
    pub id: String,
    pub name: String,
    pub root_file: &'static str,
    pub evidence: &'static [&'static str],
    pub content: &'static [ContentKind],
    pub loaders: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub struct Property {
    pub key: String,
    pub value: String,
    pub managed: bool,
}
