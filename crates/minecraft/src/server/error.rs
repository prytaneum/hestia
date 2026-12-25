use std::io;
use std::path::{Path, PathBuf};

use common::download::DownloadError;
use common::error::{AppError, ErrorCode, ErrorKind, ErrorPayload, Params};
use db::DbError;

use super::ports::PortHolder;
use crate::content::ContentError;
use crate::core::cache::FetchError;
use crate::game::GameError;
use crate::java::JavaError;
use crate::loader::LoaderError;
use crate::profiles::ProfileError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum ServerErrorCode {
    InvalidName,
    NameTaken,
    UnknownSoftware,
    UnknownSoftwareVersion,
    InvalidGameVersion,
    UnknownServer,
    InvalidProperty,
    EulaNotAccepted,
    NoServer,
    InstallFailed,
    GitRequired,
    Running,
    Busy,
    NotRunning,
    PortInUse,
    PortTaken,
    UnknownPort,
    ManagedProperty,
    OutsideServer,
    FileNotFound,
    FileExists,
    InvalidFileName,
    Crashed,
    ShimLost,
    InvalidCommand,
    ShuttingDown,
    UnknownBackup,
    BackupInterrupted,
    CopyInterrupted,
    NoServerFiles,
    NotEnoughSpace,
    UnknownTask,
    InvalidSchedule,
    InvalidPlayerName,
    InvalidReason,
    UnknownPlayer,
    PlayerOffline,
    NotApplied,
    InvalidPlayerList,
    InvalidIcon,
    NoIcon,
    Internal,
}

impl ErrorCode for ServerErrorCode {
    const DOMAIN: &'static str = "server";
}

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("server names must be 1 to 64 printable characters")]
    InvalidName,
    #[error("a server named {0:?} already exists")]
    NameTaken(String),
    #[error("server software {software:?} is not available, choose one of {}", available.join(", "))]
    UnknownSoftware {
        software: String,
        available: Vec<&'static str>,
    },
    #[error("{software} has no version {version:?} for Minecraft {game}")]
    UnknownSoftwareVersion {
        software: String,
        version: String,
        game: String,
    },
    #[error("game versions must be 1 to 64 printable characters")]
    InvalidGameVersion,
    #[error("no server is named or has id {0:?}")]
    UnknownServer(String),
    #[error("property keys must be 1 to 256 printable characters")]
    InvalidProperty,
    #[error("the Minecraft EULA must be accepted to create a server")]
    EulaNotAccepted,
    #[error("{software} has no server for Minecraft {game}")]
    NoServer {
        software: &'static str,
        game: String,
    },
    #[error("the installer failed, see the server's log")]
    InstallFailed,
    #[error("building this server needs git, install it on the computer that runs hestiad")]
    GitRequired,
    #[error("the server is running")]
    Running,
    #[error("the server is busy, wait until it finishes")]
    Busy,
    #[error("the server is not running")]
    NotRunning,
    #[error("port {0} is already in use")]
    PortInUse(u16),
    #[error("port {port} is already the {} port of {}", holder.name, holder.server)]
    PortTaken { port: u16, holder: PortHolder },
    #[error("servers of this software have no port named {name:?}, choose one of {}", available.join(", "))]
    UnknownPort {
        name: String,
        available: Vec<&'static str>,
    },
    #[error("{0} follows the ports Hestia assigned to the server")]
    ManagedProperty(&'static str),
    #[error("{} is outside the server's directory", .0.display())]
    OutsideServer(PathBuf),
    #[error("the server has no file {0:?}")]
    FileNotFound(String),
    #[error("{0:?} already exists")]
    FileExists(String),
    #[error("{0:?} is not a file name that works on every system")]
    InvalidFileName(String),
    #[error("the server exited unexpectedly{}", exit_code(*.code))]
    Crashed {
        code: Option<i32>,
        report: Option<String>,
    },
    #[error("lost the shim that runs the server; the server saves and stops on its own: {0}")]
    ShimLost(#[source] io::Error),
    #[error("commands must be a single line of 1 to 32000 characters")]
    InvalidCommand,
    #[error("hestiad is shutting down")]
    ShuttingDown,
    #[error("no finished backup has id {0:?}, or its file is gone")]
    UnknownBackup(String),
    #[error("the server or hestiad stopped before the backup was finished")]
    BackupInterrupted,
    #[error("the files were not copied: it was cancelled, or the server or hestiad stopped")]
    CopyInterrupted,
    #[error("the uploaded files have no server in them")]
    NoServerFiles,
    #[error("not enough disk space")]
    NotEnoughSpace,
    #[error("no scheduled task has id {0:?}")]
    UnknownTask(String),
    #[error("invalid schedule: {0}")]
    InvalidSchedule(String),
    #[error("player names must be 1 to 32 characters without spaces, quotes or a leading @")]
    InvalidPlayerName,
    #[error("reasons must be a single line of at most 256 characters")]
    InvalidReason,
    #[error("no Minecraft account is named {0:?}")]
    UnknownPlayer(String),
    #[error("{0} is not on the server")]
    PlayerOffline(String),
    #[error("the server did not apply the change, see its console")]
    NotApplied,
    #[error("{0} is not valid, fix or remove it")]
    InvalidPlayerList(&'static str),
    #[error("icons must be PNG or JPEG images of at most 20 MB")]
    InvalidIcon,
    #[error("{0} servers have no icon")]
    NoIcon(&'static str),
    #[error("a stored record cannot be read or written: {0}")]
    Stored(#[source] serde_json::Error),
    #[error(transparent)]
    Game(#[from] GameError),
    #[error(transparent)]
    Loader(#[from] LoaderError),
    #[error(transparent)]
    Java(#[from] JavaError),
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Content(#[from] ContentError),
    #[error(transparent)]
    Profiles(#[from] ProfileError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("{}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

fn exit_code(code: Option<i32>) -> String {
    code.map_or_else(String::new, |code| format!(" with code {code}"))
}

impl ServerError {
    pub(super) fn is_crash(&self) -> bool {
        matches!(self, Self::Crashed { .. } | Self::ShimLost(_))
    }

    pub(super) fn no_server(software: impl Into<&'static str>, game: &str) -> Self {
        Self::NoServer {
            software: software.into(),
            game: game.to_owned(),
        }
    }

    pub(crate) fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| match source.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::NotEnoughSpace,
            _ => Self::Io { path, source },
        }
    }
}

impl From<FetchError> for ServerError {
    fn from(error: FetchError) -> Self {
        Self::Game(error.into())
    }
}

impl AppError for ServerError {
    type Code = ServerErrorCode;

    fn code(&self) -> ServerErrorCode {
        match self {
            Self::InvalidName => ServerErrorCode::InvalidName,
            Self::NameTaken(_) => ServerErrorCode::NameTaken,
            Self::UnknownSoftware { .. } => ServerErrorCode::UnknownSoftware,
            Self::UnknownSoftwareVersion { .. } => ServerErrorCode::UnknownSoftwareVersion,
            Self::InvalidGameVersion => ServerErrorCode::InvalidGameVersion,
            Self::UnknownServer(_) => ServerErrorCode::UnknownServer,
            Self::InvalidProperty => ServerErrorCode::InvalidProperty,
            Self::EulaNotAccepted => ServerErrorCode::EulaNotAccepted,
            Self::NoServer { .. } => ServerErrorCode::NoServer,
            Self::InstallFailed => ServerErrorCode::InstallFailed,
            Self::GitRequired => ServerErrorCode::GitRequired,
            Self::Running => ServerErrorCode::Running,
            Self::Busy => ServerErrorCode::Busy,
            Self::NotRunning => ServerErrorCode::NotRunning,
            Self::PortInUse(_) => ServerErrorCode::PortInUse,
            Self::PortTaken { .. } => ServerErrorCode::PortTaken,
            Self::UnknownPort { .. } => ServerErrorCode::UnknownPort,
            Self::ManagedProperty(_) => ServerErrorCode::ManagedProperty,
            Self::OutsideServer(_) => ServerErrorCode::OutsideServer,
            Self::FileNotFound(_) => ServerErrorCode::FileNotFound,
            Self::FileExists(_) => ServerErrorCode::FileExists,
            Self::InvalidFileName(_) => ServerErrorCode::InvalidFileName,
            Self::Crashed { .. } => ServerErrorCode::Crashed,
            Self::ShimLost(_) => ServerErrorCode::ShimLost,
            Self::InvalidCommand => ServerErrorCode::InvalidCommand,
            Self::ShuttingDown => ServerErrorCode::ShuttingDown,
            Self::UnknownBackup(_) => ServerErrorCode::UnknownBackup,
            Self::BackupInterrupted => ServerErrorCode::BackupInterrupted,
            Self::CopyInterrupted => ServerErrorCode::CopyInterrupted,
            Self::NoServerFiles => ServerErrorCode::NoServerFiles,
            Self::NotEnoughSpace => ServerErrorCode::NotEnoughSpace,
            Self::UnknownTask(_) => ServerErrorCode::UnknownTask,
            Self::InvalidSchedule(_) => ServerErrorCode::InvalidSchedule,
            Self::InvalidPlayerName => ServerErrorCode::InvalidPlayerName,
            Self::InvalidReason => ServerErrorCode::InvalidReason,
            Self::UnknownPlayer(_) => ServerErrorCode::UnknownPlayer,
            Self::PlayerOffline(_) => ServerErrorCode::PlayerOffline,
            Self::NotApplied => ServerErrorCode::NotApplied,
            Self::InvalidPlayerList(_) => ServerErrorCode::InvalidPlayerList,
            Self::InvalidIcon => ServerErrorCode::InvalidIcon,
            Self::NoIcon(_) => ServerErrorCode::NoIcon,
            Self::Game(_)
            | Self::Loader(_)
            | Self::Java(_)
            | Self::Download(_)
            | Self::Content(_)
            | Self::Profiles(_)
            | Self::Db(_)
            | Self::Stored(_)
            | Self::Io { .. } => ServerErrorCode::Internal,
        }
    }

    fn kind(&self) -> ErrorKind {
        match self {
            Self::InvalidName
            | Self::UnknownSoftware { .. }
            | Self::UnknownSoftwareVersion { .. }
            | Self::InvalidGameVersion
            | Self::InvalidProperty
            | Self::UnknownPort { .. }
            | Self::ManagedProperty(_)
            | Self::OutsideServer(_)
            | Self::InvalidFileName(_)
            | Self::EulaNotAccepted
            | Self::NoServer { .. }
            | Self::InvalidSchedule(_)
            | Self::NoServerFiles
            | Self::InvalidPlayerName
            | Self::InvalidReason
            | Self::InvalidIcon
            | Self::NoIcon(_)
            | Self::InvalidCommand => ErrorKind::Invalid,
            Self::UnknownServer(_)
            | Self::FileNotFound(_)
            | Self::UnknownBackup(_)
            | Self::UnknownPlayer(_)
            | Self::UnknownTask(_) => ErrorKind::NotFound,
            Self::NameTaken(_)
            | Self::FileExists(_)
            | Self::Running
            | Self::Busy
            | Self::NotRunning
            | Self::PortInUse(_)
            | Self::PortTaken { .. }
            | Self::BackupInterrupted
            | Self::CopyInterrupted
            | Self::NotEnoughSpace
            | Self::GitRequired
            | Self::PlayerOffline(_)
            | Self::NotApplied
            | Self::InvalidPlayerList(_)
            | Self::ShuttingDown => ErrorKind::Conflict,
            Self::Game(error) => error.kind(),
            Self::Loader(error) => error.kind(),
            Self::Java(error) => error.kind(),
            Self::Download(error) => error.kind(),
            Self::Content(error) => error.kind(),
            Self::Profiles(error) => error.kind(),
            Self::InstallFailed
            | Self::Crashed { .. }
            | Self::ShimLost(_)
            | Self::Db(_)
            | Self::Stored(_)
            | Self::Io { .. } => ErrorKind::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::UnknownPlayer(name) | Self::PlayerOffline(name) | Self::NameTaken(name) => {
                Params::from([("name", name.clone())])
            }
            Self::UnknownSoftware {
                software,
                available,
            } => Params::from([
                ("software", software.clone()),
                ("available", available.join(", ")),
            ]),
            Self::UnknownSoftwareVersion {
                software,
                version,
                game,
            } => Params::from([
                ("software", software.clone()),
                ("version", version.clone()),
                ("game", game.clone()),
            ]),
            Self::NoServer { software, game } => {
                Params::from([("software", (*software).to_owned()), ("game", game.clone())])
            }
            Self::UnknownPort { name, available } => {
                Params::from([("name", name.clone()), ("available", available.join(", "))])
            }
            Self::NoIcon(software) => Params::from([("software", (*software).to_owned())]),
            Self::ManagedProperty(key) => Params::from([("key", (*key).to_owned())]),
            Self::OutsideServer(path) => Params::from([("path", path.display().to_string())]),
            Self::FileNotFound(path) | Self::FileExists(path) => {
                Params::from([("path", path.clone())])
            }
            Self::InvalidPlayerList(file) => Params::from([("file", (*file).to_owned())]),
            Self::InvalidSchedule(reason) => Params::from([("reason", reason.clone())]),
            Self::InvalidFileName(name) => Params::from([("name", name.clone())]),
            Self::PortInUse(port) => Params::from([("port", port.to_string())]),
            Self::PortTaken { port, holder } => Params::from([
                ("port", port.to_string()),
                ("name", holder.name.clone()),
                ("server", holder.server.clone()),
            ]),
            Self::Crashed { code, report } => {
                let code = code.map_or_else(|| "?".to_owned(), |code| code.to_string());
                let mut params = Params::from([("code", code)]);
                if let Some(report) = report {
                    params.insert("report", report.clone());
                }
                params
            }
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Game(error) => Some(ErrorPayload::of(error)),
            Self::Loader(error) => Some(ErrorPayload::of(error)),
            Self::Java(error) => Some(ErrorPayload::of(error)),
            Self::Download(error) => Some(ErrorPayload::of(error)),
            Self::Content(error) => Some(ErrorPayload::of(error)),
            Self::Profiles(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}
