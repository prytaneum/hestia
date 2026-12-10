//! Runs plugins: the registry of built-in and WASM plugins, the sandbox, the typed API each
//! package serves, and the HTTP client every request goes through.

mod api;
mod builtin;
pub mod entries;
mod error;
mod install;
mod registry;
mod runtime;
mod trust;
pub mod vetting;
pub mod wire;

pub use api::content;
pub use api::game;
pub use api::instances;
#[cfg(feature = "probe")]
pub use api::probe;
pub use api::servers;
pub use api::{Chain, ChainError, HostCalls, Reply, Settled};
pub use builtin::{Builtin, Descriptor};
pub use error::{PackageError, PluginError, UiFailure};
pub use install::sandbox_root;
pub use registry::{Admission, HostWork, ListedFile, Plugins, Provider, Providers, UiSubscription};
pub use runtime::{
    Answer, Badge, GuestError, HeldProgram, Invocation, JobOutcome, Limits, Loaded, Marked,
    NoticeLevel, Opened, Sandbox, SandboxError, Services,
};
