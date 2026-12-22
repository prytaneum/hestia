use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, ErrorCode, ErrorKind, ErrorPayload, Params};

use super::LoaderKind;
use crate::core::cache::FetchError;
use crate::game::GameError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum LoaderErrorCode {
    NotFound,
    Unsupported,
    VersionNotFound,
    Network,
    Service,
    InvalidResponse,
    Internal,
}

impl ErrorCode for LoaderErrorCode {
    const DOMAIN: &'static str = "loader";
}

#[derive(Debug, thiserror::Error)]
pub enum LoaderError {
    #[error("loader {0} is not available")]
    NotFound(LoaderKind),
    #[error("{loader} does not support Minecraft {game}")]
    Unsupported { loader: LoaderKind, game: String },
    #[error("{loader} {version} is not available for Minecraft {game}")]
    VersionNotFound {
        loader: LoaderKind,
        version: String,
        game: String,
    },
    #[error("network error: {0}")]
    Network(#[source] reqwest::Error),
    #[error("service responded with status {status}: {body}")]
    Service { status: u16, body: String },
    #[error("invalid response: {0}")]
    InvalidResponse(#[source] serde_json::Error),
    #[error("metadata listed an unsafe path {0}")]
    UnsafePath(String),
    #[error(transparent)]
    Game(#[from] GameError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("internal error: {0}")]
    Internal(String),
}

impl LoaderError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl From<FetchError> for LoaderError {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Network(source) => Self::Network(source),
            FetchError::Service { status, body } => Self::Service { status, body },
            FetchError::InvalidResponse(source) => Self::InvalidResponse(source),
        }
    }
}

impl AppError for LoaderError {
    type Code = LoaderErrorCode;

    fn code(&self) -> LoaderErrorCode {
        match self {
            Self::NotFound(_) => LoaderErrorCode::NotFound,
            Self::Unsupported { .. } => LoaderErrorCode::Unsupported,
            Self::VersionNotFound { .. } => LoaderErrorCode::VersionNotFound,
            Self::Network(_) => LoaderErrorCode::Network,
            Self::Service { .. } => LoaderErrorCode::Service,
            Self::InvalidResponse(_) | Self::UnsafePath(_) => LoaderErrorCode::InvalidResponse,
            Self::Game(_) | Self::Io { .. } | Self::Internal(_) => LoaderErrorCode::Internal,
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::Game(error) => error.kind(),
            _ => ErrorKind::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NotFound(loader) => Params::from([("loader", loader.to_string())]),
            Self::Unsupported { loader, game } => {
                Params::from([("loader", loader.to_string()), ("game", game.clone())])
            }
            Self::Service { status, .. } => Params::from([("status", status.to_string())]),
            Self::VersionNotFound {
                loader,
                version,
                game,
            } => Params::from([
                ("loader", loader.to_string()),
                ("version", version.clone()),
                ("game", game.clone()),
            ]),
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Game(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}
