use std::io;
use std::path::Path;

#[cfg(unix)]
pub(super) async fn create(
    root: &Path,
    link: &Path,
    target: &str,
    _resolved: &Path,
) -> io::Result<()> {
    let path = root.join(link);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::symlink(target, path).await
}

#[cfg(not(unix))]
pub(super) async fn create(
    root: &Path,
    link: &Path,
    _target: &str,
    resolved: &Path,
) -> io::Result<()> {
    let path = root.join(link);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::copy(root.join(resolved), path).await.map(drop)
}
