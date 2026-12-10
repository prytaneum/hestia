//! The launcher engine: config, downloads, Java, accounts, Minecraft providers,
//! and the server/instance stores with their launch pipeline. Daemon-only;
//! front-ends reach it over the socket, not by linking it.

mod accounts;
mod archive;
mod builtin;
mod cancel;
mod config;
mod content;
mod download;
mod edition;
mod engine;
mod entry;
mod error;
mod game;
mod hosted;
mod instances;
mod java;
pub mod machine;
mod net;
mod process;
pub mod quarantine;
mod reclaim;
mod roster;
mod servers;
mod skins;
mod sync;
mod transfer;

pub use accounts::{Accounts, LoginChallenge, ReauthRequired};
pub use archive::Reader;
pub use builtin::builtins;
pub use cancel::{is_cancelled, Cancel, Cancelled, Job};
pub use config::jvm::JavaSettings;
pub use config::{Config, ConfigError, Settings};
pub use content::gate::InstallGate;
pub use content::provider::{ContentProvider, InstalledFile, LatestQuery, LocalFile, UrlRef};
pub use content::Content;
pub use download::{Cache, CacheEntry, CacheUsage};
pub use edition::{config_rules, has_console, process_io, ProcessIo};
pub use engine::{
    Checked, Engine, EntryRef, ExportOutcome, ImportOutcome, InstanceUpdateSpec, LaunchRequest,
    ModpackOutcome, Repin, ServerCreateSpec, ServerListWrite, ServerUpdateSpec, Swept,
    VersionChange,
};
pub use entry::FileTree;
pub use error::error_info;
pub use game::{
    FlavorInfo, FlavorProvider, InstallRequest, Loads, Minecraft, Side, REQUIRED_JAVA_MAJORS,
};
pub use host::vetting::Policy;
pub use instances::{InstanceRecord, Instances};
pub use java::{Adoptium, Java, JavaInstallOutcome, JavaPackage, JavaProvider, JavaTarget};
pub use kernel::vetting::Hosts;
pub use minecraft::launch::{LaunchPlan, Wrapper};
pub use minecraft::loaders::Loaders;
pub use net::Network;
#[cfg(windows)]
pub use process::run_relay;
pub use process::{
    ExitObserver, ProcessEvents, ProcessSupervisor, StartError, StartObserver, StdinError,
};
pub use proto::profile::{
    AssetIndex, InstanceProfile, Library, Native, ServerJar, ServerLaunch, ServerProfile,
    ServerRuntime,
};
pub use roster::RegisterError;
pub use servers::{PortProbe, RconConfig, Schedule, ServerPhase, ServerRecord, Servers, Transport};
pub use skins::Skins;
pub use sync::Sync;
pub use transfer::{PackProvider, Vetted};
