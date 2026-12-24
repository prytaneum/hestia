use std::io;
use std::path::{Path, PathBuf};

use common::download::DownloadError;
use common::error::{AppError, ErrorCode, ErrorKind, ErrorPayload, Params};
use db::DbError;

use super::ContentKind;
use crate::core::archive::listed;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ContentErrorCode {
    NotFound,
    InvalidName,
    UnsupportedFile,
    FolderPack,
    WorldRequired,
    Unsupported,
    LoaderUnsupported,
    NoCompatibleVersion,
    DistributionBlocked,
    MissingKey,
    InvalidKey,
    KeyNotNeeded,
    InvalidArchive,
    Unarchived,
    NotAPack,
    NotPublished,
    Network,
    Service,
    InvalidResponse,
    Internal,
}

impl ErrorCode for ContentErrorCode {
    const DOMAIN: &'static str = "content";
}

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("{0} not found")]
    NotFound(String),
    #[error("{0:?} is not a valid name")]
    InvalidName(String),
    #[error("{0} is not content that can be added here")]
    UnsupportedFile(String),
    #[error("{0} is a folder, which Minecraft loads under any name: remove it instead")]
    FolderPack(String),
    #[error("data packs need a world")]
    WorldRequired,
    #[error("{provider} does not offer {kind}")]
    Unsupported { provider: String, kind: ContentKind },
    #[error("{loader} does not support {kind} content")]
    LoaderUnsupported { loader: String, kind: ContentKind },
    #[error("{project} has no version compatible with this game")]
    NoCompatibleVersion { project: String },
    #[error("{project} can only be downloaded from {url}")]
    DistributionBlocked { project: String, url: String },
    #[error("no {0} API key is configured")]
    MissingKey(String),
    #[error("{0} rejected the API key")]
    InvalidKey(String),
    #[error("{0} does not need an API key")]
    KeyNotNeeded(String),
    #[error("{0} is not a Minecraft world archive")]
    InvalidArchive(String),
    #[error("some files could not be archived: {}", listed(.0))]
    Unarchived(Vec<String>),
    #[error("{0} is not a modpack Hestia can read")]
    NotAPack(String),
    #[error("{name} is not published on {provider}")]
    NotPublished { name: String, provider: String },
    #[error("network error: {0}")]
    Network(#[source] reqwest::Error),
    #[error("{provider} responded with status {status}: {body}")]
    Service {
        provider: String,
        status: u16,
        body: String,
    },
    #[error("invalid response from {provider}: {source}")]
    InvalidResponse {
        provider: String,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Db(#[from] DbError),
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

impl ContentError {
    pub(crate) fn missing(self, wanted: impl Into<String>) -> Self {
        match self {
            Self::Service { status: 404, .. } => Self::NotFound(wanted.into()),
            error => error,
        }
    }

    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl AppError for ContentError {
    type Code = ContentErrorCode;

    fn code(&self) -> ContentErrorCode {
        match self {
            Self::NotFound(_) => ContentErrorCode::NotFound,
            Self::InvalidName(_) => ContentErrorCode::InvalidName,
            Self::UnsupportedFile(_) => ContentErrorCode::UnsupportedFile,
            Self::FolderPack(_) => ContentErrorCode::FolderPack,
            Self::WorldRequired => ContentErrorCode::WorldRequired,
            Self::Unsupported { .. } => ContentErrorCode::Unsupported,
            Self::LoaderUnsupported { .. } => ContentErrorCode::LoaderUnsupported,
            Self::NoCompatibleVersion { .. } => ContentErrorCode::NoCompatibleVersion,
            Self::DistributionBlocked { .. } => ContentErrorCode::DistributionBlocked,
            Self::MissingKey(_) => ContentErrorCode::MissingKey,
            Self::InvalidKey(_) => ContentErrorCode::InvalidKey,
            Self::KeyNotNeeded(_) => ContentErrorCode::KeyNotNeeded,
            Self::InvalidArchive(_) => ContentErrorCode::InvalidArchive,
            Self::Unarchived(_) => ContentErrorCode::Unarchived,
            Self::NotAPack(_) => ContentErrorCode::NotAPack,
            Self::NotPublished { .. } => ContentErrorCode::NotPublished,
            Self::Network(_) => ContentErrorCode::Network,
            Self::Service { .. } => ContentErrorCode::Service,
            Self::InvalidResponse { .. } => ContentErrorCode::InvalidResponse,
            Self::Db(_) | Self::Download(_) | Self::Io { .. } | Self::Internal(_) => {
                ContentErrorCode::Internal
            }
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::NotFound(_) => ErrorKind::NotFound,
            Self::InvalidName(_)
            | Self::UnsupportedFile(_)
            | Self::FolderPack(_)
            | Self::WorldRequired
            | Self::Unsupported { .. }
            | Self::LoaderUnsupported { .. }
            | Self::InvalidKey(_)
            | Self::KeyNotNeeded(_)
            | Self::InvalidArchive(_)
            | Self::NotAPack(_)
            | Self::NotPublished { .. } => ErrorKind::Invalid,
            Self::NoCompatibleVersion { .. }
            | Self::DistributionBlocked { .. }
            | Self::Unarchived(_)
            | Self::MissingKey(_) => ErrorKind::Conflict,
            Self::Network(_)
            | Self::Service { .. }
            | Self::InvalidResponse { .. }
            | Self::Db(_)
            | Self::Download(_)
            | Self::Io { .. }
            | Self::Internal(_) => ErrorKind::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NotFound(name)
            | Self::InvalidName(name)
            | Self::UnsupportedFile(name)
            | Self::FolderPack(name)
            | Self::InvalidArchive(name)
            | Self::NotAPack(name) => Params::from([("name", name.clone())]),
            Self::MissingKey(provider)
            | Self::InvalidKey(provider)
            | Self::KeyNotNeeded(provider) => Params::from([("provider", provider.clone())]),
            Self::Unarchived(skipped) => Params::from([("files", listed(skipped))]),
            Self::Unsupported { provider, kind } => {
                Params::from([("provider", provider.clone()), ("kind", kind.to_string())])
            }
            Self::LoaderUnsupported { loader, kind } => {
                Params::from([("loader", loader.clone()), ("kind", kind.to_string())])
            }
            Self::NotPublished { name, provider } => {
                Params::from([("name", name.clone()), ("provider", provider.clone())])
            }
            Self::NoCompatibleVersion { project } => Params::from([("project", project.clone())]),
            Self::DistributionBlocked { project, url } => {
                Params::from([("project", project.clone()), ("url", url.clone())])
            }
            Self::Service {
                provider, status, ..
            } => Params::from([
                ("provider", provider.clone()),
                ("status", status.to_string()),
            ]),
            Self::InvalidResponse { provider, .. } => {
                Params::from([("provider", provider.clone())])
            }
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
