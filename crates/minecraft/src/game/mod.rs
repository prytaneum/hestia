mod catalog;
mod error;
mod install;
mod library;
mod loader;
mod manager;
mod paths;
mod rules;
mod version;

pub(crate) use catalog::Versions;
pub use catalog::{GameVersion, VersionKind};
pub use error::{GameError, GameErrorCode};
pub(crate) use install::{InstalledVersion, Installer, applicable, map_to_resources};
pub(crate) use library::{Artifact, Library};
pub(crate) use loader::{LoaderContext, Loaders};
pub use loader::{LoaderError, LoaderErrorCode, LoaderKind, LoaderVersion};
pub use manager::Game;
pub use paths::GamePaths;
pub(crate) use rules::{Environment, Features, Rule, allows, arch_bits, os_name};
pub(crate) use version::{
    Argument, Arguments, AssetIndex, AssetIndexRef, ResolvedVersion, VersionInfo,
};
