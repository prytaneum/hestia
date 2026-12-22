use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use api::protocol::{Endpoint, TLS_SERVER_NAME};
use rustls::ClientConfig;
use rustls::pki_types::ServerName;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

use crate::ClientError;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn connect(
    endpoint: &Endpoint,
    tls: Option<&Arc<ClientConfig>>,
) -> Result<Box<dyn Io>, ClientError> {
    let unreachable = |source| ClientError::Unreachable {
        endpoint: endpoint.to_string(),
        source,
    };
    match endpoint {
        Endpoint::Unix(path) => unix(path).await.map_err(unreachable),
        Endpoint::Pipe(name) => pipe(name).await.map_err(unreachable),
        Endpoint::Tcp { host, port } => {
            let tls = tls.ok_or_else(|| ClientError::NotPaired(endpoint.to_string()))?;
            let server_name = ServerName::try_from(TLS_SERVER_NAME)
                .map_err(|error| rustls::Error::General(error.to_string()))?;
            let secure = async {
                let tcp = TcpStream::connect((host.as_str(), *port)).await?;
                TlsConnector::from(tls.clone())
                    .connect(server_name, tcp)
                    .await
            };
            let stream = tokio::time::timeout(CONNECT_TIMEOUT, secure)
                .await
                .unwrap_or_else(|_| Err(io::ErrorKind::TimedOut.into()))
                .map_err(unreachable)?;
            Ok(Box::new(stream))
        }
    }
}

#[cfg(unix)]
async fn unix(path: &Path) -> io::Result<Box<dyn Io>> {
    Ok(Box::new(tokio::net::UnixStream::connect(path).await?))
}

#[cfg(not(unix))]
async fn unix(_: &Path) -> io::Result<Box<dyn Io>> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(windows)]
async fn pipe(name: &str) -> io::Result<Box<dyn Io>> {
    use std::time::Duration;

    use tokio::net::windows::named_pipe::ClientOptions;

    const ERROR_PIPE_BUSY: i32 = 231;
    const ATTEMPTS: u32 = 20;
    const BACKOFF: Duration = Duration::from_millis(50);

    let mut attempt = 1;
    loop {
        match ClientOptions::new().open(name) {
            Ok(client) => return Ok(Box::new(client)),
            Err(error) if attempt < ATTEMPTS && error.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                tokio::time::sleep(BACKOFF).await;
                attempt += 1;
            }
            Err(error) => return Err(error),
        }
    }
}

#[cfg(not(windows))]
async fn pipe(_: &str) -> io::Result<Box<dyn Io>> {
    Err(io::ErrorKind::Unsupported.into())
}

pub trait Io: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin> Io for T {}
