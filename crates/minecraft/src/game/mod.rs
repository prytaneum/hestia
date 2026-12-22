mod data_version;
mod error;
mod library;
mod maven;
mod paths;
mod quick_play;
mod rules;
mod side;
mod version;

pub(crate) use data_version::data_version;
pub use error::{GameError, GameErrorCode};
pub(crate) use library::{Artifact, Library};
pub(crate) use maven::Coordinate;
pub use paths::GamePaths;
pub(crate) use quick_play::QuickPlayArguments;
pub use quick_play::QuickPlaySupport;
pub(crate) use rules::{Environment, Features, Rule, allows, arch_bits, os_name};
pub use side::Side;
pub(crate) use version::{
    Argument, Arguments, AssetIndex, AssetIndexRef, Download, InstalledVersion, Processor,
    ResolvedVersion, SidedData, VersionInfo,
};
