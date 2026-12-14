use std::io;
use std::path::{Path, PathBuf};

use common::download::DownloadError;
use common::error::{AppError, ErrorCode, ErrorPayload, Params};

use crate::java::model::{RuntimeId, Vendor};

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum JavaErrorCode {
    UnsupportedPlatform,
    NotAvailable,
    NotFound,
    InvalidRuntime,
    ProbeTimedOut,
    Network,
    Service,
    InvalidResponse,
    Internal,
}

impl ErrorCode for JavaErrorCode {
    const DOMAIN: &'static str = "java";
}

#[derive(Debug, thiserror::Error)]
pub enum JavaError {
    #[error("Java runtimes are not supported on this platform")]
    UnsupportedPlatform,
    #[error("no provider offers Java {major} for this platform")]
    NotAvailable { major: u32 },
    #[error("Java runtime {0} not found")]
    NotFound(RuntimeId),
    #[error("{} is not a valid Java runtime: {reason}", path.display())]
    InvalidRuntime { path: PathBuf, reason: String },
    #[error("probing {} timed out", path.display())]
    ProbeTimedOut { path: PathBuf },
    #[error("network error contacting {vendor}: {source}")]
    Network {
        vendor: Vendor,
        #[source]
        source: reqwest::Error,
    },
    #[error("{vendor} responded with status {status}: {body}")]
    Service {
        vendor: Vendor,
        status: u16,
        body: String,
    },
    #[error("{vendor} returned an invalid response: {source}")]
    InvalidResponse {
        vendor: Vendor,
        #[source]
        source: serde_json::Error,
    },
    #[error("{vendor} listed an unsafe path {path}")]
    UnsafePath { vendor: Vendor, path: String },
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
}

impl JavaError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl AppError for JavaError {
    type Code = JavaErrorCode;

    fn code(&self) -> JavaErrorCode {
        match self {
            Self::UnsupportedPlatform => JavaErrorCode::UnsupportedPlatform,
            Self::NotAvailable { .. } => JavaErrorCode::NotAvailable,
            Self::NotFound(_) => JavaErrorCode::NotFound,
            Self::InvalidRuntime { .. } => JavaErrorCode::InvalidRuntime,
            Self::ProbeTimedOut { .. } => JavaErrorCode::ProbeTimedOut,
            Self::Network { .. } => JavaErrorCode::Network,
            Self::Service { .. } => JavaErrorCode::Service,
            Self::InvalidResponse { .. } | Self::UnsafePath { .. } => {
                JavaErrorCode::InvalidResponse
            }
            Self::Download(_) | Self::Io { .. } | Self::Db(_) => JavaErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NotAvailable { major } => Params::from([("major", major.to_string())]),
            Self::NotFound(id) => Params::from([("id", id.to_string())]),
            Self::InvalidRuntime { path, .. } | Self::ProbeTimedOut { path } => {
                Params::from([("path", path.display().to_string())])
            }
            Self::Network { vendor, .. }
            | Self::InvalidResponse { vendor, .. }
            | Self::UnsafePath { vendor, .. } => Params::from([("vendor", vendor.to_string())]),
            Self::Service { vendor, status, .. } => Params::from([
                ("vendor", vendor.to_string()),
                ("status", status.to_string()),
            ]),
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
