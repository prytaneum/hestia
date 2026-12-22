use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, Params};

use super::StorageErrorCode;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("{0} is not an absolute path")]
    NotAbsolute(PathBuf),
    #[error("{0} is already the current home")]
    SameAsCurrent(PathBuf),
    #[error("{0} overlaps the current home")]
    Overlaps(PathBuf),
    #[error("{0} is not a directory")]
    NotADirectory(PathBuf),
    #[error("{0} is not empty")]
    NotEmpty(PathBuf),
    #[error("{path} is not writable: {source}")]
    NotWritable {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{0} is in use by another Hestia process")]
    Locked(PathBuf),
    #[error("the home is set by the HESTIA_HOME environment variable")]
    EnvOverride,
    #[error("the home is in use by a running game")]
    Busy,
    #[error("{path} uses layout {found}, this build supports up to {supported}")]
    UnsupportedLayout {
        path: PathBuf,
        found: u32,
        supported: u32,
    },
    #[error("the new home was saved, but the daemon did not restart: {0}")]
    DaemonRestart(String),
    #[error("no per-user config or data directory is set")]
    NoUserDir,
    #[error("copied data in {0} does not match the source")]
    Verification(PathBuf),
    #[error("{path} is invalid: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

impl StorageError {
    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        move |source| Self::Io {
            path: path.to_owned(),
            source,
        }
    }

    fn path(&self) -> Option<&Path> {
        match self {
            Self::NotAbsolute(path)
            | Self::SameAsCurrent(path)
            | Self::Overlaps(path)
            | Self::NotADirectory(path)
            | Self::NotEmpty(path)
            | Self::Locked(path)
            | Self::Verification(path)
            | Self::NotWritable { path, .. }
            | Self::UnsupportedLayout { path, .. }
            | Self::Parse { path, .. }
            | Self::Io { path, .. } => Some(path),
            Self::EnvOverride | Self::Busy | Self::NoUserDir | Self::DaemonRestart(_) => None,
        }
    }
}

impl AppError for StorageError {
    type Code = StorageErrorCode;

    fn code(&self) -> StorageErrorCode {
        match self {
            Self::NotAbsolute(_) => StorageErrorCode::NotAbsolute,
            Self::SameAsCurrent(_) => StorageErrorCode::SameAsCurrent,
            Self::Overlaps(_) => StorageErrorCode::Overlaps,
            Self::NotADirectory(_) => StorageErrorCode::NotADirectory,
            Self::NotEmpty(_) => StorageErrorCode::NotEmpty,
            Self::NotWritable { .. } => StorageErrorCode::NotWritable,
            Self::Locked(_) => StorageErrorCode::Locked,
            Self::EnvOverride => StorageErrorCode::EnvOverride,
            Self::Busy => StorageErrorCode::Busy,
            Self::UnsupportedLayout { .. } => StorageErrorCode::UnsupportedLayout,
            Self::Verification(_) => StorageErrorCode::Verification,
            Self::NoUserDir => StorageErrorCode::NoUserDir,
            Self::DaemonRestart(_) => StorageErrorCode::DaemonRestart,
            Self::Parse { .. } | Self::Io { .. } => StorageErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        self.path()
            .map(|path| Params::from([("path", path.display().to_string())]))
            .unwrap_or_default()
    }
}
