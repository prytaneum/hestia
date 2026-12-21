use std::time::Duration;

use api::pairing::Fingerprint;
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use super::bind::ACCEPT_BACKOFF;
use super::incoming::Sender;
use crate::DaemonError;
use crate::listener::Peer;

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

pub async fn bind(
    host: &str,
    port: u16,
    acceptor: TlsAcceptor,
    sender: Sender,
) -> Result<(), DaemonError> {
    let listener = TcpListener::bind((host, port))
        .await
        .map_err(DaemonError::io(format!("{host}:{port}")))?;

    tokio::spawn(async move {
        loop {
            let (tcp, addr) = match listener.accept().await {
                Ok(accepted) => accepted,
                Err(error) => {
                    tracing::warn!(%error, "tcp accept failed");
                    tokio::time::sleep(ACCEPT_BACKOFF).await;
                    continue;
                }
            };
            let acceptor = acceptor.clone();
            let sender = sender.clone();
            tokio::spawn(async move {
                match tokio::time::timeout(HANDSHAKE_TIMEOUT, acceptor.accept(tcp)).await {
                    Ok(Ok(stream)) => {
                        let client = stream
                            .get_ref()
                            .1
                            .peer_certificates()
                            .and_then(<[_]>::first)
                            .map(|certificate| Fingerprint::of(certificate));
                        let _ = sender
                            .send((Box::new(stream), Peer::Remote { addr, client }))
                            .await;
                    }
                    Ok(Err(error)) => tracing::debug!(%addr, %error, "tls handshake failed"),
                    Err(_) => tracing::debug!(%addr, "tls handshake timed out"),
                }
            });
        }
    });
    Ok(())
}
