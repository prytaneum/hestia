//! Backups of a server's `data/`. Instances have none: they are exported as one
//! archive instead.

use serde::{Deserialize, Serialize};

use crate::game::ProvisionProgress;
use crate::server::ServerRef;
use crate::wire::{Contract, Empty, Job, JobStarted, Scope};

/// Why a backup was taken; encoded into the archive's id.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum BackupKind {
    #[default]
    Manual,
    Scheduled,
    /// Taken automatically before a version update.
    Update,
}

impl BackupKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            BackupKind::Manual => "manual",
            BackupKind::Scheduled => "scheduled",
            BackupKind::Update => "update",
        }
    }

    pub fn parse(value: &str) -> Option<BackupKind> {
        match value {
            "manual" => Some(BackupKind::Manual),
            "scheduled" => Some(BackupKind::Scheduled),
            "update" => Some(BackupKind::Update),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct BackupInfo {
    pub id: String,
    pub kind: BackupKind,
    pub created_unix: i64,
    pub size: u64,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerBackupCreateParams {
    /// Server name or id.
    pub server: String,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerBackupRestoreParams {
    /// Server name or id.
    pub server: String,
    /// Backup id (`server.backup.list` names them).
    pub backup: String,
    /// Client-supplied job id; empty asks the daemon to allocate one.
    pub id: String,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct ServerBackupRef {
    pub server: String,
    pub backup: String,
}

/// A job. A cancel reclaims the archive being written.
pub struct ServerBackupCreate;
impl Contract for ServerBackupCreate {
    const CHANNEL: &'static str = "server.backup.create";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerBackupCreateParams;
    type Result = JobStarted;
}

pub struct ServerBackupList;
impl Contract for ServerBackupList {
    const CHANNEL: &'static str = "server.backup.list";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerRef;
    type Result = Vec<BackupInfo>;
}

/// A job. A cancel discards the staging directory, so the live data is
/// untouched.
pub struct ServerBackupRestore;
impl Contract for ServerBackupRestore {
    const CHANNEL: &'static str = "server.backup.restore";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    type Params = ServerBackupRestoreParams;
    type Result = JobStarted;
}

pub struct ServerBackupRemove;
impl Contract for ServerBackupRemove {
    const CHANNEL: &'static str = "server.backup.remove";
    const OWNERS: &'static [&'static str] = &[crate::wire::SERVERS_PLUGIN];
    const CHANGES: Option<Scope> = Some(Scope::Entries);
    type Params = ServerBackupRef;
    type Result = Empty;
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct BackupDone {
    pub backup: BackupInfo,
}

impl Job for ServerBackupCreate {
    type Progress = ProvisionProgress;
    type Done = BackupDone;
}

impl Job for ServerBackupRestore {
    type Progress = ProvisionProgress;
    type Done = BackupDone;
}
