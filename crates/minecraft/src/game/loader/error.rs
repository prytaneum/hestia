use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, ErrorCode, ErrorPayload, Params};

use super::LoaderKind;
use crate::game::GameError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum LoaderErrorCode {
    NotFound,
    VersionNotFound,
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
    #[error("{loader} {version} is not available for Minecraft {game}")]
    VersionNotFound {
        loader: LoaderKind,
        version: String,
        game: String,
    },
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

impl AppError for LoaderError {
    type Code = LoaderErrorCode;

    fn code(&self) -> LoaderErrorCode {
        match self {
            Self::NotFound(_) => LoaderErrorCode::NotFound,
            Self::VersionNotFound { .. } => LoaderErrorCode::VersionNotFound,
            Self::UnsafePath(_) => LoaderErrorCode::InvalidResponse,
            Self::Game(_) | Self::Io { .. } | Self::Internal(_) => LoaderErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NotFound(loader) => Params::from([("loader", loader.to_string())]),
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
