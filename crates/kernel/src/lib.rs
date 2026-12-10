mod api;
mod assemble;
#[cfg(feature = "sandbox")]
mod builtin;
mod bundle;
mod commands;
mod contribute;
#[cfg(feature = "sandbox")]
pub mod entries;
#[cfg(feature = "sandbox")]
mod error;
mod grant;
mod icon;
pub mod id;
#[cfg(feature = "sandbox")]
mod install;
mod manifest;
pub mod readme;
#[cfg(feature = "sandbox")]
mod registry;
#[cfg(feature = "sandbox")]
mod runtime;
mod shape;
mod trust;
pub mod vetting;
#[cfg(feature = "sandbox")]
pub mod wire;

#[cfg(feature = "sandbox")]
pub use api::content;
#[cfg(feature = "sandbox")]
pub use api::game;
#[cfg(feature = "sandbox")]
pub use api::instances;
#[cfg(feature = "probe")]
pub use api::probe;
#[cfg(feature = "sandbox")]
pub use api::servers;
#[cfg(feature = "sandbox")]
pub use api::{Chain, ChainError, HostCalls, Reply, Settled};
pub use assemble::{assemble, AssembleError, Assembled};
#[cfg(feature = "sandbox")]
pub use builtin::{Builtin, Descriptor};
pub use bundle::{
    is_locale, Bundle, BundleError, CatalogueError, ModuleError, Registered, Slotted, UiModule,
    BUNDLE_MAX, BUNDLE_MEMBERS_MAX, DEFAULT_ENTRY, MODULE,
};
pub use contribute::ContributeError;
#[cfg(feature = "sandbox")]
pub use error::{PackageError, PluginError, UiFailure};
pub use grant::{
    check_versions, denials, derive, derive_everywhere, is_plain_name, jvm, tables, widens,
    Denials, Export, Gate, GrantError, Permission, Stability, Table, KERNEL_PACKAGE,
};
pub use icon::{Icon, IconError};
#[cfg(feature = "sandbox")]
pub use install::sandbox_root;
pub use manifest::{Manifest, ManifestError, Os, ProgramEntry};
pub use readme::{Readme, ReadmeError};
#[cfg(feature = "sandbox")]
pub use registry::{Admission, HostWork, ListedFile, Plugins, Provider, Providers, UiSubscription};
#[cfg(feature = "sandbox")]
pub use runtime::{
    Answer, Badge, GuestError, HeldProgram, Invocation, JobOutcome, Limits, Loaded, Marked,
    NoticeLevel, Opened, Sandbox, SandboxError, Services,
};
pub use shape::{Shape, ShapeError};
pub use trust::{
    statement, Hplugin, Index, Link, Listing, ListingFile, Release, Revocation, Signer, TrustError,
    LIFETIME_DAYS,
};

/// Every package a plugin can import: the kernel's, the platform's and each built-in's.
pub fn table() -> Table {
    let mut table = grant::kernel_table();
    for (package, built_in) in tables::built_in() {
        table
            .merge(package, built_in)
            .expect("the built-in tables do not overlap the kernel's");
    }
    table
}
