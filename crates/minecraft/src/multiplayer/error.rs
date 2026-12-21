use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, ErrorCode, Params};

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum MultiplayerErrorCode {
    InvalidAddress,
    InvalidName,
    AlreadySaved,
    NotFound,
    UnreadableList,
    Internal,
}

impl ErrorCode for MultiplayerErrorCode {
    const DOMAIN: &'static str = "multiplayer";
}

#[derive(Debug, thiserror::Error)]
pub enum MultiplayerError {
    #[error("{0:?} is not a valid server address")]
    InvalidAddress(String),
    #[error("{0:?} is not a valid server name")]
    InvalidName(String),
    #[error("{0} is already saved")]
    AlreadySaved(String),
    #[error("server {0} not found")]
    NotFound(String),
    #[error("the server list could not be read: {0}")]
    UnreadableList(#[source] io::Error),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl MultiplayerError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl AppError for MultiplayerError {
    type Code = MultiplayerErrorCode;

    fn code(&self) -> MultiplayerErrorCode {
        match self {
            Self::InvalidAddress(_) => MultiplayerErrorCode::InvalidAddress,
            Self::InvalidName(_) => MultiplayerErrorCode::InvalidName,
            Self::AlreadySaved(_) => MultiplayerErrorCode::AlreadySaved,
            Self::NotFound(_) => MultiplayerErrorCode::NotFound,
            Self::UnreadableList(_) => MultiplayerErrorCode::UnreadableList,
            Self::Io { .. } => MultiplayerErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::InvalidAddress(address)
            | Self::AlreadySaved(address)
            | Self::NotFound(address) => Params::from([("address", address.clone())]),
            _ => Params::new(),
        }
    }
}
