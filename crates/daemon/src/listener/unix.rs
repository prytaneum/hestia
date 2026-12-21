use std::fs::Permissions;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use tokio::net::{UnixListener, UnixStream};

use super::bind::ACCEPT_BACKOFF;
use super::bind::SocketFile;
use super::incoming::Sender;
use crate::DaemonError;
use crate::listener::Peer;

const SOCKET_MODE: u32 = 0o600;
const GROUP_SOCKET_MODE: u32 = 0o660;

pub async fn bind(path: &Path, group: bool, sender: Sender) -> Result<SocketFile, DaemonError> {
    if UnixStream::connect(path).await.is_ok() {
        return Err(DaemonError::AlreadyRunning(path.display().to_string()));
    }
    match tokio::fs::remove_file(path).await {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(DaemonError::io(path.display())(error));
        }
        _ => {}
    }
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(DaemonError::io(parent.display()))?;
    }

    let listener = UnixListener::bind(path).map_err(DaemonError::io(path.display()))?;
    let socket = SocketFile(path.to_owned());
    let mode = if group {
        GROUP_SOCKET_MODE
    } else {
        SOCKET_MODE
    };
    std::fs::set_permissions(path, Permissions::from_mode(mode))
        .map_err(DaemonError::io(path.display()))?;

    tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    if sender.send((Box::new(stream), Peer::Local)).await.is_err() {
                        return;
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "unix socket accept failed");
                    tokio::time::sleep(ACCEPT_BACKOFF).await;
                }
            }
        }
    });
    Ok(socket)
}
