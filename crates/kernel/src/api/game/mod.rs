//! `hestia:game`, a platform package: the Minecraft services every feature
//! shares (flavors, Java, accounts, processes) and the two extension points a
//! plugin fills (`flavor-provider`, `java-provider`). The host provides it, so
//! it has no built-in: an import of it is always satisfied and it can never be
//! disabled. Fabric serves instances and servers alike, so a provider must not
//! depend on either.

mod bindings;
mod convert;
mod exports;
mod host;
mod records;

pub(crate) use crate::grant::game::{FLAVOR_PROVIDE, JAVA_PROVIDE};
pub use crate::manifest::Os;
pub(crate) use exports::{check_exports, FLAVOR_PROVIDER, JAVA_PROVIDER};
pub(crate) use exports::{FlavorOp, Flavored, JavaOp, Javaed};
pub(crate) use host::link;
pub use records::{Arch, FlavorDecl, JavaPackage, PlannedFile, Prerequisite, Side};
