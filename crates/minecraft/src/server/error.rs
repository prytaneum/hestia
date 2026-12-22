use std::io;
use std::path::{Path, PathBuf};

use common::download::DownloadError;
use common::error::{AppError, ErrorCode, ErrorKind, ErrorPayload, Params};
use db::DbError;

use crate::java::JavaError;
use crate::loader::LoaderError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ServerErrorCode {
    InvalidName,
    NameTaken,
    UnknownSoftware,
    InvalidGameVersion,
    UnknownServer,
    InvalidProperty,
    EulaNotAccepted,
    NoServer,
    Running,
    NotRunning,
    PortInUse,
    Crashed,
    ShimLost,
    InvalidCommand,
    ShuttingDown,
    Internal,
}

impl ErrorCode for ServerErrorCode {
    const DOMAIN: &'static str = "server";
}

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("server names must be 1 to 64 printable characters")]
    InvalidName,
    #[error("a server named {0:?} already exists")]
    NameTaken(String),
    #[error("server software {0:?} is not available")]
    UnknownSoftware(String),
    #[error("game versions must be 1 to 64 printable characters")]
    InvalidGameVersion,
    #[error("no server is named or has id {0:?}")]
    UnknownServer(String),
    #[error("property keys must be 1 to 256 printable characters")]
    InvalidProperty,
    #[error("the Minecraft EULA must be accepted to create a server")]
    EulaNotAccepted,
    #[error("Mojang offers no server for Minecraft {0}")]
    NoServer(String),
    #[error("the server is running")]
    Running,
    #[error("the server is not running")]
    NotRunning,
    #[error("port {0} is already in use")]
    PortInUse(u16),
    #[error("the server exited unexpectedly{}", exit_code(*.0))]
    Crashed(Option<i32>),
    #[error("lost the shim that runs the server; the server saves and stops on its own: {0}")]
    ShimLost(#[source] io::Error),
    #[error("commands must be a single line of 1 to 32000 characters")]
    InvalidCommand,
    #[error("hestiad is shutting down")]
    ShuttingDown,
    #[error(transparent)]
    Loader(#[from] LoaderError),
    #[error(transparent)]
    Java(#[from] JavaError),
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

fn exit_code(code: Option<i32>) -> String {
    code.map_or_else(String::new, |code| format!(" with code {code}"))
}

impl ServerError {
    pub(super) fn is_crash(&self) -> bool {
        matches!(self, Self::Crashed(_) | Self::ShimLost(_))
    }

    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl AppError for ServerError {
    type Code = ServerErrorCode;

    fn code(&self) -> ServerErrorCode {
        match self {
            Self::InvalidName => ServerErrorCode::InvalidName,
            Self::NameTaken(_) => ServerErrorCode::NameTaken,
            Self::UnknownSoftware(_) => ServerErrorCode::UnknownSoftware,
            Self::InvalidGameVersion => ServerErrorCode::InvalidGameVersion,
            Self::UnknownServer(_) => ServerErrorCode::UnknownServer,
            Self::InvalidProperty => ServerErrorCode::InvalidProperty,
            Self::EulaNotAccepted => ServerErrorCode::EulaNotAccepted,
            Self::NoServer(_) => ServerErrorCode::NoServer,
            Self::Running => ServerErrorCode::Running,
            Self::NotRunning => ServerErrorCode::NotRunning,
            Self::PortInUse(_) => ServerErrorCode::PortInUse,
            Self::Crashed(_) => ServerErrorCode::Crashed,
            Self::ShimLost(_) => ServerErrorCode::ShimLost,
            Self::InvalidCommand => ServerErrorCode::InvalidCommand,
            Self::ShuttingDown => ServerErrorCode::ShuttingDown,
            Self::Loader(_) | Self::Java(_) | Self::Download(_) | Self::Db(_) | Self::Io { .. } => {
                ServerErrorCode::Internal
            }
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::InvalidName
            | Self::UnknownSoftware(_)
            | Self::InvalidGameVersion
            | Self::InvalidProperty
            | Self::EulaNotAccepted
            | Self::NoServer(_)
            | Self::InvalidCommand => ErrorKind::Invalid,
            Self::UnknownServer(_) => ErrorKind::NotFound,
            Self::NameTaken(_)
            | Self::Running
            | Self::NotRunning
            | Self::PortInUse(_)
            | Self::ShuttingDown => ErrorKind::Conflict,
            Self::Loader(error) => error.kind(),
            Self::Java(error) => error.kind(),
            Self::Download(error) => error.kind(),
            Self::Crashed(_) | Self::ShimLost(_) | Self::Db(_) | Self::Io { .. } => {
                ErrorKind::Internal
            }
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NameTaken(name) => Params::from([("name", name.clone())]),
            Self::UnknownSoftware(software) => Params::from([("software", software.clone())]),
            Self::UnknownServer(server) => Params::from([("server", server.clone())]),
            Self::NoServer(version) => Params::from([("version", version.clone())]),
            Self::PortInUse(port) => Params::from([("port", port.to_string())]),
            Self::Crashed(code) => Params::from([(
                "code",
                code.map_or_else(|| "?".to_owned(), |code| code.to_string()),
            )]),
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Loader(error) => Some(ErrorPayload::of(error)),
            Self::Java(error) => Some(ErrorPayload::of(error)),
            Self::Download(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}
