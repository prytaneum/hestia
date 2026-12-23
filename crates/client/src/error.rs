use std::fmt::Display;
use std::io;
use std::path::PathBuf;

use api::protocol::ParseError;
use common::error::{AppError, ErrorCode, ErrorPayload, Params};
use storage::StorageError;

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("cannot reach {endpoint}: {source}")]
    Unreachable {
        endpoint: String,
        #[source]
        source: io::Error,
    },
    #[error("{0} is not paired: add it with a join token from `hestia pair`")]
    NotPaired(String),
    #[error("{0} is not a tcp endpoint, only tcp endpoints are paired")]
    NotTcp(String),
    #[error("context {0:?} does not exist")]
    UnknownContext(String),
    #[error("context {0:?} already exists")]
    ContextExists(String),
    #[error("invalid context name {0:?}: use up to 64 letters, digits, '-' or '_'")]
    InvalidContextName(String),
    #[error(transparent)]
    InvalidEndpoint(ParseError),
    #[error(transparent)]
    InvalidToken(ParseError),
    #[error("the default context cannot be changed")]
    DefaultContext,
    #[error("hestiad is not installed")]
    DaemonNotInstalled,
    #[error("hestiad was not found at {}", .0.display())]
    DaemonBinaryMissing(PathBuf),
    #[error("{} is not a hestiad binary", .0.display())]
    InvalidDaemonBinary(PathBuf),
    #[error("hestiad exited during startup: {0}")]
    DaemonExited(String),
    #[error("hestiad did not answer after starting")]
    DaemonStartTimeout,
    #[error("hestiad did not stop in time")]
    DaemonStopTimeout,
    #[error("autostart needs the hestiad service from the hestia-server package")]
    AutostartUnavailable,
    #[error("systemctl --user {0} hestiad.service failed")]
    ServiceFailed(&'static str),
    #[error("daemon connection failed: {0}")]
    Protocol(#[from] hyper::Error),
    #[error("daemon request failed: {0}")]
    Request(hyper_util::client::legacy::Error),
    #[error("daemon connection failed: {0}")]
    Socket(Box<tokio_tungstenite::tungstenite::Error>),
    #[error("the daemon closed the connection")]
    Disconnected,
    #[error("unexpected daemon response: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("{}", payload.detail)]
    Daemon { payload: ErrorPayload },
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("tls: {0}")]
    Tls(#[from] rustls::Error),
    #[error("certificate: {0}")]
    Certificate(#[from] rcgen::Error),
    #[error("invalid file {path}: {source}")]
    File {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{0} is a folder, only files can be uploaded")]
    FolderUpload(String),
    #[error("there is no server in {name:?}: it has no {missing}")]
    NoServer { name: String, missing: String },
    #[error("{target}: {source}")]
    Io {
        target: String,
        #[source]
        source: io::Error,
    },
}

impl ClientError {
    pub(crate) fn io(target: impl Display) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::Io {
            target: target.to_string(),
            source,
        }
    }
}

impl AppError for ClientError {
    type Code = ClientErrorCode;

    fn code(&self) -> ClientErrorCode {
        match self {
            Self::Unreachable { .. } => ClientErrorCode::Unreachable,
            Self::NotPaired(_) => ClientErrorCode::NotPaired,
            Self::NotTcp(_) => ClientErrorCode::NotTcp,
            Self::UnknownContext(_) => ClientErrorCode::UnknownContext,
            Self::ContextExists(_) => ClientErrorCode::ContextExists,
            Self::InvalidContextName(_) => ClientErrorCode::InvalidContextName,
            Self::InvalidEndpoint(_) => ClientErrorCode::InvalidEndpoint,
            Self::InvalidToken(_) => ClientErrorCode::InvalidToken,
            Self::DefaultContext => ClientErrorCode::DefaultContext,
            Self::DaemonNotInstalled => ClientErrorCode::DaemonNotInstalled,
            Self::DaemonBinaryMissing(_) => ClientErrorCode::DaemonBinaryMissing,
            Self::InvalidDaemonBinary(_) => ClientErrorCode::InvalidDaemonBinary,
            Self::DaemonExited(_) => ClientErrorCode::DaemonExited,
            Self::DaemonStartTimeout => ClientErrorCode::DaemonStartTimeout,
            Self::DaemonStopTimeout => ClientErrorCode::DaemonStopTimeout,
            Self::AutostartUnavailable => ClientErrorCode::AutostartUnavailable,
            Self::ServiceFailed(_) => ClientErrorCode::ServiceFailed,
            Self::FolderUpload(_) => ClientErrorCode::FolderUpload,
            Self::NoServer { .. } => ClientErrorCode::NoServer,
            Self::Protocol(_)
            | Self::Request(_)
            | Self::Socket(_)
            | Self::Disconnected
            | Self::Decode(_) => ClientErrorCode::Protocol,
            Self::Daemon { .. }
            | Self::Storage(_)
            | Self::Tls(_)
            | Self::Certificate(_)
            | Self::File { .. }
            | Self::Io { .. } => ClientErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::FolderUpload(name) => Params::from([("name", name.clone())]),
            Self::NoServer { name, missing } => {
                Params::from([("name", name.clone()), ("missing", missing.clone())])
            }
            Self::DaemonBinaryMissing(path) | Self::InvalidDaemonBinary(path) => {
                Params::from([("path", path.display().to_string())])
            }
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Daemon { payload, .. } if !payload.code.is_empty() => Some(payload.clone()),
            Self::Storage(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ClientErrorCode {
    Unreachable,
    NotPaired,
    NotTcp,
    UnknownContext,
    ContextExists,
    InvalidContextName,
    InvalidEndpoint,
    InvalidToken,
    DefaultContext,
    DaemonNotInstalled,
    DaemonBinaryMissing,
    InvalidDaemonBinary,
    DaemonExited,
    DaemonStartTimeout,
    DaemonStopTimeout,
    AutostartUnavailable,
    ServiceFailed,
    FolderUpload,
    NoServer,
    Protocol,
    Internal,
}

impl ErrorCode for ClientErrorCode {
    const DOMAIN: &'static str = "client";
}
