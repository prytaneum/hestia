use std::fmt;
use std::path::{Path, PathBuf};
use ts_rs::TS;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::core::host::Arch;

#[derive(
    Debug,
    Clone,
    Copy,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    strum::Display,
    strum::EnumString,
    strum::IntoStaticStr,
    strum::EnumIter,
    TS,
)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum Vendor {
    #[default]
    Mojang,
    Adoptium,
    Zulu,
}

impl Vendor {
    pub(crate) fn order(preferred: Self) -> Vec<Self> {
        std::iter::once(preferred)
            .chain(<Self as strum::IntoEnumIterator>::iter().filter(|vendor| *vendor != preferred))
            .collect()
    }
}

const CUSTOM: &str = "custom";
const DETECTED: &str = "detected";

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(transparent)]
pub struct RuntimeId(String);

impl RuntimeId {
    pub fn managed(vendor: Vendor, key: impl fmt::Display) -> Self {
        Self(format!("{vendor}-{key}"))
    }

    pub(crate) fn jdk(major: u32) -> Self {
        Self::managed(Vendor::Adoptium, format!("jdk-{major}"))
    }

    pub fn custom(id: Uuid) -> Self {
        Self(format!("{CUSTOM}-{id}"))
    }

    pub(crate) fn from_raw(raw: String) -> Self {
        Self(raw)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn detected(executable: &Path) -> Self {
        let digest = Sha256::digest(executable.as_os_str().as_encoded_bytes());
        let hash: String = digest[..8]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Self(format!("{DETECTED}-{hash}"))
    }

    pub(crate) fn custom_id(&self) -> Option<Uuid> {
        self.0.strip_prefix(CUSTOM)?.strip_prefix('-')?.parse().ok()
    }

    pub(crate) fn managed_parts(&self) -> Option<(Vendor, &str)> {
        let (vendor, key) = self.0.split_once('-')?;
        Some((vendor.parse().ok()?, key))
    }
}

impl fmt::Display for RuntimeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind", content = "vendor", rename_all = "snake_case")]
#[ts(rename = "RuntimeSource")]
pub enum Source {
    Managed(Vendor),
    Custom,
    Detected,
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct Runtime {
    pub id: RuntimeId,
    pub source: Source,
    pub major: u32,
    pub version: String,
    pub vendor: String,
    pub arch: Arch,
    pub executable: PathBuf,
}

impl Runtime {
    pub fn home(&self) -> Option<PathBuf> {
        self.executable
            .parent()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirement {
    pub component: Option<String>,
    #[serde(rename = "majorVersion")]
    pub major: u32,
}

impl Requirement {
    pub(crate) fn preferred_id(&self) -> Option<RuntimeId> {
        self.component
            .as_deref()
            .map(|component| RuntimeId::managed(Vendor::Mojang, component))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct Release {
    pub id: RuntimeId,
    pub vendor: Vendor,
    pub major: u32,
    pub version: String,
    pub revision: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[ts(rename = "JavaUpdate")]
pub struct Update {
    pub runtime: RuntimeId,
    pub installed: String,
    pub available: Release,
}
