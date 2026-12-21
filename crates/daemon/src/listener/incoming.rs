use std::io;
use std::net::SocketAddr;

use api::pairing::Fingerprint;
use axum::extract::connect_info::Connected;
use axum::serve::IncomingStream;
use axum::serve::Listener;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;

const BACKLOG: usize = 64;

pub trait Io: AsyncRead + AsyncWrite + Send + Unpin {}

impl<T: AsyncRead + AsyncWrite + Send + Unpin> Io for T {}

pub type Connection = (Box<dyn Io>, Peer);
pub type Sender = mpsc::Sender<Connection>;

pub struct Incoming {
    receiver: mpsc::Receiver<Connection>,
}

impl Incoming {
    pub fn channel() -> (Sender, Self) {
        let (sender, receiver) = mpsc::channel(BACKLOG);
        (sender, Self { receiver })
    }
}

impl Listener for Incoming {
    type Io = Box<dyn Io>;
    type Addr = Peer;

    async fn accept(&mut self) -> Connection {
        match self.receiver.recv().await {
            Some(connection) => connection,
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<Peer> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

#[derive(Debug, Clone)]
pub enum Peer {
    Local,
    Remote {
        addr: SocketAddr,
        client: Option<Fingerprint>,
    },
}

impl Connected<IncomingStream<'_, Incoming>> for Peer {
    fn connect_info(stream: IncomingStream<'_, Incoming>) -> Self {
        stream.remote_addr().clone()
    }
}
