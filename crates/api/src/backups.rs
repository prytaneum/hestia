use chrono::{DateTime, Utc};
use common::error::ErrorPayload;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::protocol::{Data, Download, Method, Route};
use crate::servers::Server;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub id: Uuid,
    pub kind: BackupKind,
    #[serde(flatten)]
    pub state: BackupState,
    pub server: String,
    pub software: String,
    pub software_version: Option<String>,
    pub game_version: String,
    pub contents: BackupContents,
    pub skipped: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BackupKind {
    Manual,
    Automatic,
    BeforeRestore,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum BackupState {
    Running,
    Finished { size: u64 },
    Failed { error: ErrorPayload },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct BackupContents {
    pub worlds: u64,
    pub content: u64,
    pub other: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct Backups {
    pub backups: Vec<Backup>,
    pub available: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ListBackups {
    pub server: String,
}

impl Route for ListBackups {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/servers/{server}/backups";
    type Body = ();
    type Response = Data<Backups>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CreateBackup {
    pub server: String,
}

impl Route for CreateBackup {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/servers/{server}/backups";
    type Body = ();
    type Response = Data<Backup>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct ListOrphanedBackups {}

impl Route for ListOrphanedBackups {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/backups";
    type Body = ();
    type Response = Data<Vec<Backup>>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct GetBackup {
    pub backup: String,
}

impl Route for GetBackup {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/backups/{backup}";
    type Body = ();
    type Response = Data<Backup>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RemoveBackup {
    pub backup: String,
}

impl Route for RemoveBackup {
    const METHOD: Method = Method::Delete;
    const PATH: &'static str = "/v1/backups/{backup}";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct RestoreBackup {
    pub backup: String,
}

impl Route for RestoreBackup {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/backups/{backup}/restore";
    type Body = ();
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct CreateFromBackup {
    pub backup: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct NewServerName {
    pub name: String,
}

impl Route for CreateFromBackup {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/backups/{backup}/server";
    type Body = NewServerName;
    type Response = Data<Server>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadBackup {
    pub backup: String,
}

impl Download for DownloadBackup {
    const PATH: &'static str = "/v1/backups/{backup}/content";
}
