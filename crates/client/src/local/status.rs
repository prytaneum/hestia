use api::system::Version;
use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "state", rename_all = "snake_case")]
#[ts(rename = "LocalDaemonStatus")]
pub enum LocalStatus {
    NotInstalled,
    Stopped,
    Running { version: Version },
}
