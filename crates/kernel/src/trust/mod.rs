mod error;
#[cfg(feature = "sandbox")]
mod fetch;
mod hplugin;
mod index;
#[cfg(feature = "sandbox")]
mod repositories;
mod signature;
#[cfg(feature = "sandbox")]
mod stored;

pub use error::TrustError;
#[cfg(feature = "loopback")]
pub(crate) use fetch::loopback;
#[cfg(feature = "sandbox")]
pub(crate) use fetch::{policy, Fetched, PolicyFor};
pub use hplugin::{statement, Hplugin};
#[cfg(feature = "sandbox")]
pub(crate) use index::{accepts, is_newer};
pub use index::{Index, Listing, ListingIcon, Release, Revocation, LIFETIME_DAYS};
#[cfg(feature = "sandbox")]
pub(crate) use repositories::{pinned, Repositories, Repository};
#[cfg(feature = "sandbox")]
pub(crate) use signature::same_key;
pub use signature::Signer;
#[cfg(feature = "sandbox")]
pub(crate) use stored::Indexes;

#[cfg(feature = "sandbox")]
// An author key is official only by being listed here: an index never makes a key official,
// and no repository may pin one of these.
pub const OFFICIAL_KEYS: &[&str] = &[];
