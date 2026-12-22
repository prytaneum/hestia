use std::io;
use std::path::{Path, PathBuf};

use common::download::DownloadError;
use common::error::{AppError, ErrorCode, ErrorKind, ErrorPayload, Params};

use crate::core::cache::FetchError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum GameErrorCode {
    VersionNotFound,
    Network,
    Service,
    InvalidResponse,
    Processor,
    Internal,
}

impl ErrorCode for GameErrorCode {
    const DOMAIN: &'static str = "game";
}

#[derive(Debug, thiserror::Error)]
pub enum GameError {
    #[error("Minecraft version {0} not found")]
    VersionNotFound(String),
    #[error("network error: {0}")]
    Network(#[source] reqwest::Error),
    #[error("service responded with status {status}: {body}")]
    Service { status: u16, body: String },
    #[error("invalid response: {0}")]
    InvalidResponse(#[source] serde_json::Error),
    #[error("metadata listed an unsafe path {0}")]
    UnsafePath(String),
    #[error("install processor {jar} failed: {detail}")]
    Processor { jar: String, detail: String },
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("internal error: {0}")]
    Internal(String),
}

impl GameError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl From<FetchError> for GameError {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Network(source) => Self::Network(source),
            FetchError::Service { status, body } => Self::Service { status, body },
            FetchError::InvalidResponse(source) => Self::InvalidResponse(source),
        }
    }
}

impl AppError for GameError {
    type Code = GameErrorCode;

    fn code(&self) -> GameErrorCode {
        match self {
            Self::VersionNotFound(_) => GameErrorCode::VersionNotFound,
            Self::Network(_) => GameErrorCode::Network,
            Self::Service { .. } => GameErrorCode::Service,
            Self::InvalidResponse(_) | Self::UnsafePath(_) => GameErrorCode::InvalidResponse,
            Self::Processor { .. } => GameErrorCode::Processor,
            Self::Download(_) | Self::Io { .. } | Self::Internal(_) => GameErrorCode::Internal,
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::VersionNotFound(_) => ErrorKind::NotFound,
            _ => ErrorKind::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::VersionNotFound(version) => Params::from([("version", version.clone())]),
            Self::Service { status, .. } => Params::from([("status", status.to_string())]),
            Self::Processor { jar, .. } => Params::from([("jar", jar.clone())]),
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Download(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}
