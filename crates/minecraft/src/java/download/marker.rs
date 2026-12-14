use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::core::fs;
use crate::core::host::Arch;
use crate::java::{JavaError, Runtime, RuntimeId, Source, Vendor};

const FILE_NAME: &str = ".hestia-runtime.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Marker {
    pub id: RuntimeId,
    pub vendor: Vendor,
    pub major: u32,
    pub version: String,
    pub java_vendor: String,
    pub arch: Arch,
    pub executable: PathBuf,
    pub revision: String,
}

impl Marker {
    pub(crate) async fn read(dir: &Path) -> Option<Self> {
        fs::read_json(&dir.join(FILE_NAME)).await
    }

    pub(crate) async fn write(&self, dir: &Path) -> Result<(), JavaError> {
        let path = dir.join(FILE_NAME);
        fs::write_json(&path, self)
            .await
            .map_err(JavaError::io(&path))
    }

    pub(crate) fn runtime(&self, dir: &Path) -> Runtime {
        Runtime {
            id: self.id.clone(),
            source: Source::Managed(self.vendor),
            major: self.major,
            version: self.version.clone(),
            vendor: self.java_vendor.clone(),
            arch: self.arch,
            executable: dir.join(&self.executable),
        }
    }
}
