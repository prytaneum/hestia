use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::java::JavaError;

const FILE_NAME: &str = "hestia-java.jar";
const BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/java/libs/hestia-java.jar"));

pub(super) const MAIN_CLASS: &str = "hestia.probe.JavaProbe";

pub(super) async fn install(dir: &Path) -> Result<PathBuf, JavaError> {
    let target = dir.join(FILE_NAME);
    if tokio::fs::read(&target)
        .await
        .is_ok_and(|existing| existing == BYTES)
    {
        return Ok(target);
    }

    tokio::fs::create_dir_all(dir)
        .await
        .map_err(JavaError::io(dir))?;
    let staged = dir.join(format!("{FILE_NAME}.{}.tmp", Uuid::new_v4()));
    tokio::fs::write(&staged, BYTES)
        .await
        .map_err(JavaError::io(&staged))?;
    tokio::fs::rename(&staged, &target)
        .await
        .map_err(JavaError::io(&target))?;
    tracing::debug!(path = %target.display(), "probe jar installed");
    Ok(target)
}
