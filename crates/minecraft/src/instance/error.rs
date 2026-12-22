use std::io;
use std::path::{Path, PathBuf};

use common::error::{AppError, ErrorCode, ErrorPayload, Params};
use uuid::Uuid;

use crate::auth::AuthError;
use crate::content::ContentError;
use crate::game::GameError;
use crate::java::JavaError;
use crate::loader::LoaderError;
use crate::multiplayer::MultiplayerError;

#[derive(Debug, Clone, Copy, strum::IntoStaticStr, strum::EnumIter)]
#[strum(serialize_all = "snake_case")]
pub enum InstanceErrorCode {
    NotFound,
    InvalidName,
    InvalidIcon,
    NoAccount,
    UnsupportedPlatform,
    Running,
    ScreenshotNotFound,
    InvalidScreenshot,
    QuickPlayUnsupported,
    ImportNotFound,
    ImportUnsupported,
    ExportFormatNotFound,
    Internal,
}

impl ErrorCode for InstanceErrorCode {
    const DOMAIN: &'static str = "instance";
}

#[derive(Debug, thiserror::Error)]
pub enum InstanceError {
    #[error("instance {0} not found")]
    NotFound(Uuid),
    #[error("instance names must be 1 to 64 printable characters")]
    InvalidName,
    #[error("instance icon must be a PNG, JPEG, WebP or GIF image within the size limit")]
    InvalidIcon,
    #[error("no Minecraft account is signed in")]
    NoAccount,
    #[error("this Minecraft version is not supported on this platform")]
    UnsupportedPlatform,
    #[error("instance {0} is running")]
    Running(Uuid),
    #[error("screenshot {0} not found")]
    ScreenshotNotFound(String),
    #[error("screenshot {name} could not be decoded: {source}")]
    InvalidScreenshot {
        name: String,
        #[source]
        source: image::ImageError,
    },
    #[error("this Minecraft version cannot open that directly")]
    QuickPlayUnsupported,
    #[error("{0} could not be found")]
    ImportNotFound(String),
    #[error("{0} cannot be imported")]
    ImportUnsupported(String),
    #[error("export format {0} is not available")]
    ExportFormatNotFound(String),
    #[error(transparent)]
    Game(#[from] GameError),
    #[error(transparent)]
    Loader(#[from] LoaderError),
    #[error(transparent)]
    Java(#[from] JavaError),
    #[error(transparent)]
    Auth(#[from] AuthError),
    #[error(transparent)]
    Content(#[from] ContentError),
    #[error(transparent)]
    Multiplayer(#[from] MultiplayerError),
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
    pub fn io(path: &Path) -> impl FnOnce(io::Error) -> Self {
        let path = path.to_path_buf();
        move |source| Self::Io { path, source }
    }
}

impl AppError for InstanceError {
    type Code = InstanceErrorCode;

    fn code(&self) -> InstanceErrorCode {
        match self {
            Self::NotFound(_) => InstanceErrorCode::NotFound,
            Self::InvalidName => InstanceErrorCode::InvalidName,
            Self::InvalidIcon => InstanceErrorCode::InvalidIcon,
            Self::NoAccount => InstanceErrorCode::NoAccount,
            Self::UnsupportedPlatform => InstanceErrorCode::UnsupportedPlatform,
            Self::Running(_) => InstanceErrorCode::Running,
            Self::ScreenshotNotFound(_) => InstanceErrorCode::ScreenshotNotFound,
            Self::InvalidScreenshot { .. } => InstanceErrorCode::InvalidScreenshot,
            Self::QuickPlayUnsupported => InstanceErrorCode::QuickPlayUnsupported,
            Self::ImportNotFound(_) => InstanceErrorCode::ImportNotFound,
            Self::ImportUnsupported(_) => InstanceErrorCode::ImportUnsupported,
            Self::ExportFormatNotFound(_) => InstanceErrorCode::ExportFormatNotFound,
            Self::Game(_)
            | Self::Loader(_)
            | Self::Java(_)
            | Self::Auth(_)
            | Self::Content(_)
            | Self::Multiplayer(_)
            | Self::Io { .. }
            | Self::Db(_)
            | Self::Internal(_) => InstanceErrorCode::Internal,
        }
    }

    fn params(&self) -> Params {
        match self {
            Self::ScreenshotNotFound(name) | Self::InvalidScreenshot { name, .. } => {
                Params::from([("name", name.clone())])
            }
            Self::ImportNotFound(name)
            | Self::ImportUnsupported(name)
            | Self::ExportFormatNotFound(name) => Params::from([("name", name.clone())]),
            _ => Params::new(),
        }
    }

    fn delegate(&self) -> Option<ErrorPayload> {
        match self {
            Self::Game(error) => Some(ErrorPayload::of(error)),
            Self::Loader(error) => Some(ErrorPayload::of(error)),
            Self::Java(error) => Some(ErrorPayload::of(error)),
            Self::Auth(error) => Some(ErrorPayload::of(error)),
            Self::Content(error) => Some(ErrorPayload::of(error)),
            Self::Multiplayer(error) => Some(ErrorPayload::of(error)),
            _ => None,
        }
    }
}
