use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, ErrorCode, Params};

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum SkinErrorCode {
    NotFound,
    NotAPng,
    UnsupportedSize,
    RateLimited,
    Network,
    Service,
    InvalidResponse,
    Internal,
}

impl ErrorCode for SkinErrorCode {
    const DOMAIN: &'static str = "skins";
}

#[derive(Debug, thiserror::Error)]
pub enum SkinError {
    #[error("skin {0} not found")]
    NotFound(String),
    #[error("{0} is not a PNG image")]
    NotAPng(String),
    #[error("skins must be 64x64 or 64x32, not {width}x{height}")]
    UnsupportedSize { width: u32, height: u32 },
    #[error("network error contacting Mojang: {0}")]
    Network(#[source] reqwest::Error),
    #[error("Mojang responded with status {status}: {body}")]
    Service { status: u16, body: String },
    #[error("invalid response from Mojang: {0}")]
    InvalidResponse(String),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Db(#[from] db::DbError),
}

impl SkinError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl AppError for SkinError {
    type Code = SkinErrorCode;

    fn code(&self) -> SkinErrorCode {
        match self {
            Self::NotFound(_) => SkinErrorCode::NotFound,
            Self::NotAPng(_) => SkinErrorCode::NotAPng,
            Self::UnsupportedSize { .. } => SkinErrorCode::UnsupportedSize,
            Self::Network(_) => SkinErrorCode::Network,
            Self::Service { status: 429, .. } => SkinErrorCode::RateLimited,
            Self::Service { .. } => SkinErrorCode::Service,
            Self::InvalidResponse(_) => SkinErrorCode::InvalidResponse,
            Self::Io { .. } | Self::Db(_) => SkinErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::NotAPng(name) => Params::from([("name", name.clone())]),
            Self::UnsupportedSize { width, height } => {
                Params::from([("width", width.to_string()), ("height", height.to_string())])
            }
            Self::Service { status, .. } => Params::from([("status", status.to_string())]),
            _ => Params::new(),
        }
    }
}
