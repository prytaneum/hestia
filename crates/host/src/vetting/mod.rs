//! The one HTTP client every request of Hestia goes through, applying the destination rules of
//! [`kernel::vetting`].

mod client;
mod policy;
mod resolver;

pub use policy::{read, Failure, Limits, Policy};
pub use resolver::was_refused;
