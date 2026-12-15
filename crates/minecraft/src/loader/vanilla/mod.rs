mod catalog;
mod loader;

pub(super) use catalog::Catalog;
pub use catalog::{GameVersion, VersionKind};
pub(super) use loader::Vanilla;
