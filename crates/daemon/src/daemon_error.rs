use std::fmt::Display;
use std::io;
use std::path::PathBuf;

use api::protocol::Endpoint;
use db::DbError;
use storage::StorageError;

#[derive(Debug, thiserror::Error)]
pub enum DaemonError {
    #[error("another daemon is already listening on {0}")]
    AlreadyRunning(String),
    #[error("another daemon is already using {0}")]
    HomeInUse(String),
    #[error("{0} cannot be listened on by this platform's daemon")]
    UnsupportedHost(Endpoint),
    #[error("invalid file {path}: {source}")]
    File {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("certificate: {0}")]
    Certificate(#[from] rcgen::Error),
    #[error("tls: {0}")]
    Tls(#[from] rustls::Error),
    #[error("{target}: {source}")]
    Io {
        target: String,
        #[source]
        source: io::Error,
    },
}

impl DaemonError {
    pub(crate) fn io(target: impl Display) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::Io {
            target: target.to_string(),
            source,
        }
    }
}
