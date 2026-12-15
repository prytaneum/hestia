use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::auth::Auth;
use crate::game::{Game, LoaderKind};
use crate::java::{Java, RuntimeId};
use crate::launch::{GameProcess, Runner};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Instance {
    pub id: Uuid,
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub java_runtime: Option<RuntimeId>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
    pub created_at: DateTime<Utc>,
    pub last_played_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewInstance {
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstanceUpdate {
    pub name: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub java_runtime: Option<RuntimeId>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LaunchOptions {
    pub account: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LaunchWarning {
    JavaMismatch { expected: u32, found: u32 },
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Stage {
    Resolving,
    Java { done: u64, total: u64 },
    Downloading { done: u64, total: u64 },
    Processing { done: u64, total: u64 },
    Starting,
}

pub struct Launched {
    pub process: GameProcess,
    pub offline: bool,
    pub warnings: Vec<LaunchWarning>,
}

#[derive(Clone, Copy)]
pub struct Toolkit<'a> {
    pub game: &'a Game,
    pub java: &'a Java,
    pub runner: &'a dyn Runner,
}

pub struct Launcher<'a> {
    pub toolkit: Toolkit<'a>,
    pub auth: &'a Auth,
}
