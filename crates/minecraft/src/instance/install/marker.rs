use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::host::Arch;
use crate::instance::InstanceError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct InstallMarker {
    pub revision: String,
    pub java_arch: Arch,
}

impl InstallMarker {
    pub(super) async fn read(path: &Path) -> Option<Self> {
        let bytes = tokio::fs::read(path).await.ok()?;
        serde_json::from_slice(&bytes)
            .inspect_err(|error| {
                tracing::warn!(path = %path.display(), %error, "invalid install marker");
            })
            .ok()
    }

    pub(super) async fn write(&self, path: &Path) -> Result<(), InstanceError> {
        let bytes =
            serde_json::to_vec(self).map_err(|error| InstanceError::Internal(error.to_string()))?;
        tokio::fs::write(path, bytes)
            .await
            .map_err(InstanceError::io(path))
    }
}
