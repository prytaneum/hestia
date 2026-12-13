use std::io;
use std::path::Path;
use std::time::Duration;

use crate::java::JavaError;

const RENAME_ATTEMPTS: u32 = 5;
const RENAME_BACKOFF: Duration = Duration::from_millis(200);

pub(super) async fn commit(staged: &Path, target: &Path, trash: &Path) -> Result<(), JavaError> {
    if let Some(parent) = target.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(JavaError::io(parent))?;
    }

    if !tokio::fs::try_exists(target).await.unwrap_or(false) {
        return rename(staged, target).await.map_err(JavaError::io(target));
    }

    rename(target, trash).await.map_err(JavaError::io(target))?;
    if let Err(error) = rename(staged, target).await {
        if let Err(restore) = rename(trash, target).await {
            tracing::error!(%restore, "failed to restore previous runtime");
        }
        return Err(JavaError::io(target)(error));
    }
    discard(trash).await;
    Ok(())
}

pub(super) async fn retire(target: &Path, trash: &Path) -> Result<(), JavaError> {
    rename(target, trash).await.map_err(JavaError::io(target))?;
    discard(trash).await;
    Ok(())
}

pub(super) async fn discard(path: &Path) {
    if let Err(error) = tokio::fs::remove_dir_all(path).await
        && error.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(path = %path.display(), %error, "failed to remove directory, left for startup cleanup");
    }
}

async fn rename(from: &Path, to: &Path) -> io::Result<()> {
    let mut attempt = 1;
    loop {
        match tokio::fs::rename(from, to).await {
            Err(error)
                if attempt < RENAME_ATTEMPTS && error.kind() == io::ErrorKind::PermissionDenied =>
            {
                tracing::warn!(attempt, from = %from.display(), %error, "rename blocked, retrying");
                tokio::time::sleep(RENAME_BACKOFF * attempt).await;
                attempt += 1;
            }
            result => return result,
        }
    }
}
