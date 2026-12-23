mod error;
mod info;
mod kind;
mod loader_trait;
mod modded;
mod patch;
mod registry;
mod resolver;
mod vanilla;

pub use error::{LoaderError, LoaderErrorCode};
pub use info::LoaderInfo;
pub use kind::LoaderKind;
pub use loader_trait::LoaderVersion;
use loader_trait::{GameSupport, Loader};
use patch::{VersionPatch, merge};
pub use registry::Loaders;
pub(crate) use resolver::{matching, recommended, short_version};
pub use vanilla::{GameVersion, VersionKind};
