mod api;
#[cfg(feature = "sandbox")]
mod builtin;
mod commands;
#[cfg(feature = "sandbox")]
pub mod entries;
#[cfg(feature = "sandbox")]
mod error;
mod grant;
pub mod id;
#[cfg(feature = "sandbox")]
mod install;
mod manifest;
#[cfg(feature = "sandbox")]
mod registry;
#[cfg(feature = "sandbox")]
mod runtime;
mod shape;
mod trust;
pub mod vetting;

#[cfg(feature = "sandbox")]
pub use api::game;
pub use api::instances;
#[cfg(feature = "probe")]
pub use api::probe;
pub use api::servers;
#[cfg(feature = "sandbox")]
pub use api::{Chain, ChainError, HostCalls, Reply, Settled};
#[cfg(feature = "sandbox")]
pub use builtin::{Builtin, Descriptor};
#[cfg(feature = "sandbox")]
pub use error::{PackageError, PluginError};
pub use grant::{
    check_versions, denials, derive, derive_everywhere, jvm, widens, Denials, Gate, GrantError,
    Permission, Stability, Table, KERNEL_PACKAGE,
};
#[cfg(feature = "sandbox")]
pub use install::sandbox_root;
pub use manifest::{Manifest, ManifestError, Os, ProgramEntry};
#[cfg(feature = "sandbox")]
pub use registry::{Admission, HostWork, Plugins, Provider, Providers};
#[cfg(feature = "sandbox")]
pub use runtime::{
    Answer, GuestError, HeldProgram, Invocation, JobOutcome, Limits, Loaded, NoticeLevel, Opened,
    Sandbox, SandboxError, Services,
};
pub use shape::{Shape, ShapeError};
pub use trust::{
    statement, Hplugin, Index, Listing, Release, Revocation, Signer, TrustError, LIFETIME_DAYS,
};

/// The kernel and platform packages; the registry extends it with the built-ins'.
pub fn table() -> Table {
    grant::kernel_table()
}

/// [`table`] with every built-in package's, which `hestia plugin check` derives a grant against
/// without a registry.
pub fn author_table() -> Table {
    let mut table = grant::kernel_table();
    for (package, built_in) in api::tables() {
        table
            .merge(package, built_in)
            .expect("the built-in tables do not overlap the kernel's");
    }
    table
}
