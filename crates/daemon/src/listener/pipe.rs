use std::io::ErrorKind;

use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

use super::bind::ACCEPT_BACKOFF;
use super::incoming::Sender;
use crate::DaemonError;
use crate::listener::Peer;

pub fn bind(name: &str, sender: Sender) -> Result<(), DaemonError> {
    let first = ServerOptions::new()
        .first_pipe_instance(true)
        .create(name)
        .map_err(|error| match error.kind() {
            ErrorKind::PermissionDenied => DaemonError::AlreadyRunning(name.to_owned()),
            _ => DaemonError::io(name)(error),
        })?;

    let name = name.to_owned();
    tokio::spawn(async move {
        let mut server = first;
        loop {
            let connected = server.connect().await;
            let Some(next) = create(&name).await else {
                return;
            };
            let instance = std::mem::replace(&mut server, next);
            match connected {
                Ok(()) => {
                    if sender
                        .send((Box::new(instance), Peer::Local))
                        .await
                        .is_err()
                    {
                        return;
                    }
                }
                Err(error) => tracing::warn!(%error, "named pipe connect failed"),
            }
        }
    });
    Ok(())
}

async fn create(name: &str) -> Option<NamedPipeServer> {
    loop {
        match ServerOptions::new().create(name) {
            Ok(server) => return Some(server),
            Err(error) if error.kind() == ErrorKind::PermissionDenied => {
                tracing::error!(%error, "named pipe was taken over, stopping");
                return None;
            }
            Err(error) => {
                tracing::warn!(%error, "could not create named pipe instance");
                tokio::time::sleep(ACCEPT_BACKOFF).await;
            }
        }
    }
}
