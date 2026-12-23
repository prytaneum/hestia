use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::protocol::{Data, Method, Route};

pub const API_VERSION: &str = "1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub version: String,
    pub api_version: String,
    pub os: String,
    pub arch: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<PathBuf>,
}

impl Version {
    pub fn current(version: &str) -> Self {
        Self {
            version: version.to_owned(),
            api_version: API_VERSION.to_owned(),
            os: std::env::consts::OS.to_owned(),
            arch: std::env::consts::ARCH.to_owned(),
            executable: None,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Ping {}

impl Route for Ping {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/_ping";
    type Body = ();
    type Response = ();
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct GetVersion {}

impl Route for GetVersion {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/version";
    type Body = ();
    type Response = Data<Version>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
pub struct GetDiskUsage {}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DiskUsage {
    pub servers: Vec<ServerDiskUsage>,
    pub game_files: u64,
    pub java: u64,
    pub cache: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
pub struct ServerDiskUsage {
    pub id: Uuid,
    pub name: String,
    pub size: u64,
}

impl Route for GetDiskUsage {
    const METHOD: Method = Method::Get;
    const PATH: &'static str = "/v1/disk-usage";
    type Body = ();
    type Response = Data<DiskUsage>;
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Shutdown {}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShutdownOptions {
    #[serde(default)]
    pub keep_servers: bool,
}

impl Route for Shutdown {
    const METHOD: Method = Method::Post;
    const PATH: &'static str = "/v1/shutdown";
    type Body = ShutdownOptions;
    type Response = ();
}
