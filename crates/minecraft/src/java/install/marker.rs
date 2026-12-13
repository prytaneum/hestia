use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::host::Arch;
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
        let path = dir.join(FILE_NAME);
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "failed to read runtime marker");
                return None;
            }
        };
        serde_json::from_slice(&bytes)
            .inspect_err(|error| {
                tracing::warn!(path = %path.display(), %error, "invalid runtime marker");
            })
            .ok()
    }

    pub(crate) async fn write(&self, dir: &Path) -> Result<(), JavaError> {
        let path = dir.join(FILE_NAME);
        let bytes = serde_json::to_vec_pretty(self).map_err(|error| JavaError::Io {
            path: path.clone(),
            source: error.into(),
        })?;
        tokio::fs::write(&path, bytes)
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
