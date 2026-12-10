//! What the registry keeps of the repositories it trusts, and how it fetches from them.

mod fetch;
mod repositories;
mod stored;

#[cfg(feature = "loopback")]
pub(crate) use fetch::loopback;
pub(crate) use fetch::{listed_file, policy, Fetched, PolicyFor};
pub(crate) use repositories::{pinned, Repositories, Repository};
pub(crate) use stored::Indexes;

pub const OFFICIAL_KEYS: &[&str] = &[];
