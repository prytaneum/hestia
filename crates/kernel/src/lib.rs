//! The rules of a plugin: its manifest, package, grant and trust. Running one is `host`'s.

pub mod device;
pub mod grant;
pub mod id;
pub mod manifest;
pub mod package;
mod trust;
pub mod vetting;

pub use grant::{
    check_versions, denials, derive, derive_everywhere, is_plain_name, jvm, widens, Denials,
    Export, Gate, GrantError, Permission, Stability, Table, KERNEL_PACKAGE,
};
pub use manifest::{ContributeError, Manifest, ManifestError, Os, ProgramEntry};
pub use package::{
    assemble, is_locale, AssembleError, Assembled, Bundle, BundleError, CatalogueError, Icon,
    IconError, ModuleError, Readme, ReadmeError, Registered, Shape, ShapeError, Slotted, UiModule,
    BUNDLE_MAX, BUNDLE_MEMBERS_MAX, DEFAULT_ENTRY, MODULE,
};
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
