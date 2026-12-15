mod error;
mod kind;
mod loader_trait;
mod modded;
mod patch;
mod registry;
mod resolver;
mod vanilla;

pub use error::{LoaderError, LoaderErrorCode};
pub use kind::LoaderKind;
pub use loader_trait::LoaderVersion;
use loader_trait::{ErasedLoader, GameSupport, Loader, LoaderContext};
use patch::{VersionPatch, merge};
pub use registry::Loaders;
pub use vanilla::{GameVersion, VersionKind};
