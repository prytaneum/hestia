use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{Coordinate, Library, Rule, Side};
use crate::java::Requirement;

const LEGACY_JAVA_COMPONENT: &str = "jre-legacy";
const LEGACY_JAVA_MAJOR: u32 = 8;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct VersionInfo {
    pub id: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_time: Option<DateTime<Utc>>,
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
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub data: BTreeMap<String, SidedData>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub processors: Vec<Processor>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct VersionDownloads {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<Download>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub server: Option<Download>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Download {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

impl VersionInfo {
    pub(crate) fn download(&self, side: Side) -> Option<&Download> {
        let downloads = self.downloads.as_ref()?;
        match side {
            Side::Client => downloads.client.as_ref(),
            Side::Server => downloads.server.as_ref(),
        }
    }

    pub(crate) fn java_requirement(&self) -> Requirement {
        self.java_version.clone().unwrap_or(Requirement {
            component: Some(LEGACY_JAVA_COMPONENT.to_owned()),
            major: LEGACY_JAVA_MAJOR,
        })
    }

    pub(crate) fn library_version(&self, group: &str, artifact: &str) -> Option<&str> {
        self.libraries
            .iter()
            .filter_map(|library| Coordinate::parse(&library.name))
            .find(|coordinate| coordinate.group == group && coordinate.artifact == artifact)
            .map(|coordinate| coordinate.version)
    }

    pub(crate) fn log_config(&self) -> Option<&LoggingConfig> {
        self.logging.as_ref()?.client.as_ref()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Arguments {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub game: Vec<Argument>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub jvm: Vec<Argument>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum Argument {
    Plain(String),
    Conditional {
        rules: Vec<Rule>,
        value: ArgumentValue,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub(crate) enum ArgumentValue {
    One(String),
    Many(Vec<String>),
}

impl ArgumentValue {
    pub(crate) fn values(&self) -> &[String] {
        match self {
            Self::One(value) => std::slice::from_ref(value),
            Self::Many(values) => values,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssetIndexRef {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct AssetIndex {
    pub objects: BTreeMap<String, AssetObject>,
    #[serde(default, rename = "virtual")]
    pub is_virtual: bool,
    #[serde(default)]
    pub map_to_resources: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct AssetObject {
    pub hash: String,
    pub size: u64,
}

impl AssetObject {
    pub(crate) fn relative(&self) -> Option<String> {
        let valid = self.hash.len() == 40 && self.hash.bytes().all(|byte| byte.is_ascii_hexdigit());
        valid.then(|| format!("{}/{}", &self.hash[..2], self.hash))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct Logging {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<LoggingConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct LoggingConfig {
    pub argument: String,
    pub file: LogFile,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct LogFile {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Processor {
    pub jar: String,
    #[serde(default)]
    pub classpath: Vec<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sides: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outputs: Option<BTreeMap<String, String>>,
}

impl Processor {
    pub(crate) fn runs_on(&self, side: Side) -> bool {
        let side: &str = side.into();
        self.sides
            .as_ref()
            .is_none_or(|sides| sides.iter().any(|candidate| candidate == side))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SidedData {
    pub client: String,
    pub server: String,
}

impl SidedData {
    pub(crate) fn get(&self, side: Side) -> &str {
        match side {
            Side::Client => &self.client,
            Side::Server => &self.server,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct ResolvedVersion {
    pub id: String,
    pub game: String,
    pub info: VersionInfo,
}

pub(crate) struct InstalledVersion {
    pub index_id: String,
    pub index: AssetIndex,
    pub log_config: Option<PathBuf>,
}
