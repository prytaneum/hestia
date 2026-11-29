mod error;
#[cfg(feature = "sandbox")]
mod fetch;
mod hplugin;
mod index;
mod link;
#[cfg(feature = "sandbox")]
mod repositories;
mod signature;
#[cfg(feature = "sandbox")]
mod stored;

pub use error::TrustError;
#[cfg(feature = "loopback")]
pub(crate) use fetch::loopback;
#[cfg(feature = "sandbox")]
pub(crate) use fetch::{listed_file, policy, Fetched, PolicyFor};
pub use hplugin::{statement, Hplugin};
#[cfg(feature = "sandbox")]
pub(crate) use index::{accepts, is_newer};
pub use index::{Index, Listing, ListingFile, Release, Revocation, LIFETIME_DAYS};
pub use link::Link;
#[cfg(feature = "sandbox")]
pub(crate) use repositories::{pinned, Repositories, Repository};
#[cfg(feature = "sandbox")]
pub(crate) use signature::same_key;
pub use signature::Signer;
#[cfg(feature = "sandbox")]
pub(crate) use stored::Indexes;

#[cfg(feature = "sandbox")]
pub const OFFICIAL_KEYS: &[&str] = &[];
