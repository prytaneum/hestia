//! The host provides this package, so it has no built-in: an import of it is always satisfied
//! and it can never be disabled. A provider must not depend on servers or instances alone.

pub(super) mod bindings;
mod convert;
mod exports;
mod host;
mod records;

pub(crate) use exports::{check_exports, FLAVOR_PROVIDER, JAVA_PROVIDER};
pub(crate) use exports::{FlavorOp, Flavored, JavaOp, Javaed};
pub(crate) use host::link;
pub(crate) use kernel::grant::tables::game::{FLAVOR_PROVIDE, JAVA_PROVIDE};
pub use kernel::Os;
pub use records::{Arch, FlavorDecl, JavaPackage, PlannedFile, Prerequisite, Side};
