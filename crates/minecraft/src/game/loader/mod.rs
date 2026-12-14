mod error;
mod kind;
mod patch;
mod registry;
mod vanilla;
mod version_loader;

pub use error::{LoaderError, LoaderErrorCode};
pub use kind::LoaderKind;
pub(crate) use patch::{VersionPatch, merge};
pub(crate) use registry::Loaders;
use version_loader::ErasedLoader;
pub use version_loader::LoaderVersion;
pub(crate) use version_loader::{Loader, LoaderContext};
