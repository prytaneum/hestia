use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, ErrorCode, ErrorKind, Params};
use db::DbError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ServerErrorCode {
    InvalidName,
    NameTaken,
    UnknownSoftware,
    InvalidGameVersion,
    UnknownServer,
    InvalidProperty,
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
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl ServerError {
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
            Self::Db(_) | Self::Io { .. } => ServerErrorCode::Internal,
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::InvalidName
            | Self::UnknownSoftware(_)
            | Self::InvalidGameVersion
            | Self::InvalidProperty => ErrorKind::Invalid,
            Self::UnknownServer(_) => ErrorKind::NotFound,
            Self::NameTaken(_) => ErrorKind::Conflict,
            Self::Db(_) | Self::Io { .. } => ErrorKind::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NameTaken(name) => Params::from([("name", name.clone())]),
            Self::UnknownSoftware(software) => Params::from([("software", software.clone())]),
            Self::UnknownServer(server) => Params::from([("server", server.clone())]),
            _ => Params::new(),
        }
    }
}
