use std::{io, path::PathBuf};

use crate::error::{AppError, Params};

use super::DownloadErrorCode;

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error("network error downloading {url}: {source}")]
    Network {
        url: String,
        #[source]
        source: reqwest::Error,
    },
    #[error("download of {url} failed with status {status}")]
    Status { url: String, status: u16 },
    #[error("integrity check failed for {url}: expected {expected}, got {actual}")]
    Integrity {
        url: String,
        expected: String,
        actual: String,
    },
    #[error("download of {url} stalled")]
    Stalled { url: String },
    #[error("i/o error on {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl DownloadError {
    pub(in crate::download) fn io(path: impl Into<PathBuf>) -> impl FnOnce(io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }

    pub(in crate::download) fn is_retryable(&self) -> bool {
        match self {
            Self::Network { .. } | Self::Stalled { .. } | Self::Integrity { .. } => true,
            Self::Status { status, .. } => *status == 429 || *status >= 500,
            Self::Io { .. } => false,
        }
    }
}

impl AppError for DownloadError {
    type Code = DownloadErrorCode;

    fn code(&self) -> DownloadErrorCode {
        match self {
            Self::Network { .. } => DownloadErrorCode::Network,
            Self::Status { .. } => DownloadErrorCode::Status,
            Self::Integrity { .. } => DownloadErrorCode::Integrity,
            Self::Stalled { .. } => DownloadErrorCode::Stalled,
            Self::Io { .. } => DownloadErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::Network { url, .. } | Self::Integrity { url, .. } | Self::Stalled { url } => {
                Params::from([("url", url.clone())])
            }
            Self::Status { url, status } => {
                Params::from([("url", url.clone()), ("status", status.to_string())])
            }
            Self::Io { path, .. } => Params::from([("path", path.display().to_string())]),
        }
    }
}
