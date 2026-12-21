use api::system::Version;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum LocalStatus {
    NotInstalled,
    Stopped,
    Running { version: Version },
}
