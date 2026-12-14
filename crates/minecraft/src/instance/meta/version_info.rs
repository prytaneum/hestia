use serde::{Deserialize, Serialize};

use super::logging::Logging;
use super::{Arguments, AssetIndexRef, Library, LoggingConfig};
use crate::java::Requirement;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VersionInfo {
    pub id: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    pub main_class: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minecraft_arguments: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<Arguments>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asset_index: Option<AssetIndexRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assets: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub downloads: Option<VersionDownloads>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java_version: Option<Requirement>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logging: Option<Logging>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct VersionDownloads {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<Download>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Download {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

impl VersionInfo {
    pub(crate) fn client(&self) -> Option<&Download> {
        self.downloads.as_ref()?.client.as_ref()
    }

    pub(crate) fn log_config(&self) -> Option<&LoggingConfig> {
        self.logging.as_ref()?.client.as_ref()
    }
}
