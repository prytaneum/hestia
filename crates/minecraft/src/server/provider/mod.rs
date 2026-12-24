mod jvm;
mod provider_trait;
mod registry;

pub use crate::loader::LoaderVersion as SoftwareVersion;
pub(super) use jvm::EULA_FILE;
pub use jvm::JvmToolkit;
pub use provider_trait::JavaVersions;
use provider_trait::ServerProvider;
pub(super) use provider_trait::{
    Certainty, Commands, IconFile, Launch, LogLayout, PlayerLines, Recognised, Setup,
    SoftwareProfile, WorldLayout,
};
pub(super) use registry::Providers;
