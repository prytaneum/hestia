use std::marker::PhantomData;
use std::time::Duration;

use api::protocol::{ErrorEnvelope, Socket};
use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::tungstenite::error::ProtocolError;
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{WebSocketStream, client_async};

use crate::ClientError;
use crate::transport::Io;

const SILENCE_TIMEOUT: Duration = Duration::from_secs(90);

pub struct Connection<S> {
    stream: WebSocketStream<Box<dyn Io>>,
    socket: PhantomData<fn() -> S>,
}

impl<S: Socket> Connection<S> {
    pub(crate) async fn open(io: Box<dyn Io>, uri: String) -> Result<Self, ClientError> {
        let (stream, _) = client_async(uri, io).await.map_err(refused)?;
        Ok(Self {
            stream,
            socket: PhantomData,
        })
    }

    pub async fn send(&mut self, request: &S::Request) -> Result<(), ClientError> {
        let text = serde_json::to_string(request)?;
        self.stream
            .send(Message::Text(text.into()))
            .await
            .map_err(socket)
    }

    pub async fn next(&mut self) -> Result<S::Event, ClientError> {
        loop {
            let message = tokio::time::timeout(SILENCE_TIMEOUT, self.stream.next())
                .await
                .ok()
                .flatten()
                .ok_or(ClientError::Disconnected)?
                .map_err(socket)?;
            match message {
                Message::Text(text) => match serde_json::from_str(&text) {
                    Ok(event) => return Ok(event),
                    Err(error) => tracing::debug!(%error, "ignoring an unknown daemon event"),
                },
                Message::Close(_) => return Err(ClientError::Disconnected),
                _ => {}
            }
        }
    }
}

fn socket(error: Error) -> ClientError {
    match error {
        Error::ConnectionClosed | Error::Protocol(ProtocolError::ResetWithoutClosingHandshake) => {
            ClientError::Disconnected
        }
        error => ClientError::Socket(Box::new(error)),
    }
}

fn refused(error: Error) -> ClientError {
    if let Error::Http(response) = &error
        && let Some(body) = response.body()
        && let Ok(envelope) = serde_json::from_slice::<ErrorEnvelope>(body)
    {
        return ClientError::Daemon {
            payload: envelope.error,
        };
    }
    socket(error)
}
