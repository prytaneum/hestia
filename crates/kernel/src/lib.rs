//! The rules of a plugin: its manifest, package, grant and trust. Running one is `host`'s.

mod assemble;
pub mod bundle;
pub mod commands;
mod contribute;
pub mod grant;
pub mod icon;
pub mod id;
pub mod manifest;
pub mod readme;
mod shape;
mod trust;
pub mod vetting;

pub use assemble::{assemble, AssembleError, Assembled};
pub use bundle::{
    is_locale, Bundle, BundleError, CatalogueError, ModuleError, Registered, Slotted, UiModule,
    BUNDLE_MAX, BUNDLE_MEMBERS_MAX, DEFAULT_ENTRY, MODULE,
};
pub use contribute::ContributeError;
pub use grant::{
    check_versions, denials, derive, derive_everywhere, is_plain_name, jvm, widens, Denials,
    Export, Gate, GrantError, Permission, Stability, Table, KERNEL_PACKAGE,
};
pub use icon::{Icon, IconError};
pub use manifest::{Manifest, ManifestError, Os, ProgramEntry};
pub use readme::{Readme, ReadmeError};
pub use shape::{Shape, ShapeError};
pub use trust::{
    accepts, is_newer, same_key, statement, Hplugin, Index, Link, Listing, ListingFile, Release,
    Revocation, Signer, TrustError, LIFETIME_DAYS,
};

/// Every package a plugin can import: the kernel's, the platform's and each built-in's.
pub fn table() -> Table {
    let mut table = grant::kernel_table();
    for (package, built_in) in grant::tables::built_in() {
        table
            .merge(package, built_in)
            .expect("the built-in tables do not overlap the kernel's");
    }
    table
}
