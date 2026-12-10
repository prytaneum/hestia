use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::warning::WarningInfo;
use crate::wire::{Contract, Empty};

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct DaemonStatusResult {
    pub pid: i64,
    pub version: String,
    pub uptime_seconds: i64,
    pub home: PathBuf,
    pub log: PathBuf,
    /// Documents this daemon could not read and set aside since it started.
    pub quarantined: Vec<WarningInfo>,
}

pub struct DaemonStatus;
impl Contract for DaemonStatus {
    const CHANNEL: &'static str = "daemon.status";
    type Params = Empty;
    type Result = DaemonStatusResult;
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct DaemonStopParams {
    /// False (the default) leaves supervised processes running. The daemon never
    /// asks: a front-end settles that with the user before calling.
    pub stop_processes: bool,
}

#[derive(Serialize, Deserialize, Default, Debug, Clone)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct DaemonStopResult {
    pub stopping: bool,
}

pub struct DaemonStop;
impl Contract for DaemonStop {
    const CHANNEL: &'static str = "daemon.stop";
    type Params = DaemonStopParams;
    type Result = DaemonStopResult;
}
