use std::path::PathBuf;
use std::time::Duration;

use api::protocol::Endpoint;
use tokio_rustls::TlsAcceptor;

use super::Incoming;
use crate::DaemonError;

pub(super) const ACCEPT_BACKOFF: Duration = Duration::from_millis(100);

pub struct Listeners {
    pub incoming: Incoming,
    pub sockets: Vec<SocketFile>,
}

pub async fn bind(
    endpoints: &[Endpoint],
    tls: Option<&TlsAcceptor>,
    group_socket: bool,
) -> Result<Listeners, DaemonError> {
    #[cfg(not(unix))]
    let _ = group_socket;
    let (sender, incoming) = Incoming::channel();
    let mut sockets = Vec::new();

    for endpoint in endpoints {
        let unsupported = || DaemonError::UnsupportedHost(endpoint.clone());
        let socket = match endpoint {
            #[cfg(unix)]
            Endpoint::Unix(path) => {
                Some(super::unix::bind(path, group_socket, sender.clone()).await?)
            }
            #[cfg(windows)]
            Endpoint::Pipe(name) => {
                super::pipe::bind(name, sender.clone())?;
                None
            }
            Endpoint::Tcp { host, port } => {
                let tls = tls.cloned().ok_or_else(unsupported)?;
                super::tcp::bind(host, *port, tls, sender.clone()).await?;
                None
            }
            _ => return Err(unsupported()),
        };
        sockets.extend(socket);
        tracing::info!(%endpoint, "listening");
    }

    Ok(Listeners { incoming, sockets })
}

pub struct SocketFile(pub(super) PathBuf);

impl Drop for SocketFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
