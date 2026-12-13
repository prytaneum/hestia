use std::{io, path::Path};

#[cfg(unix)]
pub(super) async fn mark_executable(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mut permissions = tokio::fs::metadata(path).await?.permissions();
    permissions.set_mode(permissions.mode() | 0o111);
    tokio::fs::set_permissions(path, permissions).await
}

#[cfg(not(unix))]
pub(super) async fn mark_executable(_path: &Path) -> io::Result<()> {
    Ok(())
}
