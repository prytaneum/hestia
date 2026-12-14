use std::io;
use std::path::{Path, PathBuf};

use common::download::DownloadError;
use common::error::{AppError, ErrorPayload, Params};
use uuid::Uuid;

use super::InstanceErrorCode;
use crate::auth::AuthError;
use crate::cache::FetchError;
use crate::instance::LoaderKind;
use crate::java::JavaError;

#[derive(Debug, thiserror::Error)]
pub enum InstanceError {
    #[error("instance {0} not found")]
    NotFound(Uuid),
    #[error("instance name must not be empty")]
    InvalidName,
    #[error("Minecraft version {0} not found")]
    VersionNotFound(String),
    #[error("loader {0} is not available")]
    LoaderNotFound(LoaderKind),
    #[error("{loader} {version} is not available for Minecraft {game}")]
    LoaderVersionNotFound {
        loader: LoaderKind,
        version: String,
        game: String,
    },
    #[error("no Minecraft account is signed in")]
    NoAccount,
    #[error("this Minecraft version is not supported on this platform")]
    UnsupportedPlatform,
    #[error("instance {0} is running")]
    Running(Uuid),
    #[error("network error: {0}")]
    Network(#[source] reqwest::Error),
    #[error("service responded with status {status}: {body}")]
    Service { status: u16, body: String },
    #[error("invalid response: {0}")]
    InvalidResponse(#[source] serde_json::Error),
    #[error("metadata listed an unsafe path {0}")]
    UnsafePath(String),
    #[error(transparent)]
    Java(#[from] JavaError),
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Db(#[from] db::DbError),
    #[error("internal error: {0}")]
    Internal(String),
}

impl InstanceError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl From<FetchError> for InstanceError {
    fn from(error: FetchError) -> Self {
        match error {
            FetchError::Network(source) => Self::Network(source),
            FetchError::Service { status, body } => Self::Service { status, body },
            FetchError::InvalidResponse(source) => Self::InvalidResponse(source),
        }
    }
}

impl AppError for InstanceError {
    type Code = InstanceErrorCode;

    fn code(&self) -> InstanceErrorCode {
        match self {
            Self::NotFound(_) => InstanceErrorCode::NotFound,
            Self::InvalidName => InstanceErrorCode::InvalidName,
            Self::VersionNotFound(_) => InstanceErrorCode::VersionNotFound,
            Self::LoaderNotFound(_) => InstanceErrorCode::LoaderNotFound,
            Self::LoaderVersionNotFound { .. } => InstanceErrorCode::LoaderVersionNotFound,
            Self::NoAccount => InstanceErrorCode::NoAccount,
            Self::UnsupportedPlatform => InstanceErrorCode::UnsupportedPlatform,
            Self::Running(_) => InstanceErrorCode::Running,
            Self::Network(_) => InstanceErrorCode::Network,
            Self::Service { .. } => InstanceErrorCode::Service,
            Self::InvalidResponse(_) | Self::UnsafePath(_) => InstanceErrorCode::InvalidResponse,
            Self::Java(_)
            | Self::Auth(_)
            | Self::Download(_)
            | Self::Io { .. }
            | Self::Db(_)
            | Self::Internal(_) => InstanceErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::VersionNotFound(version) => Params::from([("version", version.clone())]),
            Self::LoaderNotFound(loader) => Params::from([("loader", loader.to_string())]),
            Self::LoaderVersionNotFound {
                loader,
                version,
                game,
            } => Params::from([
                ("loader", loader.to_string()),
                ("version", version.clone()),
                ("game", game.clone()),
            ]),
            Self::Service { status, .. } => Params::from([("status", status.to_string())]),
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Java(error) => Some(ErrorPayload::of(error)),
            Self::Auth(error) => Some(ErrorPayload::of(error)),
            Self::Download(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}
