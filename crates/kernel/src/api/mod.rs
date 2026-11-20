//! What a built-in adds to expose a WIT package: a `<package>/` directory with
//! its table, its adapter (the generated `Host` traits over [`HostCalls`], with
//! conversions in `convert`) and the calls into the extension points it
//! defines. Nothing else in the kernel changes. The kernel's own package keeps
//! its table in `grant/kernel.rs` and its adapters in `runtime`.
//!
//! A platform package (`game`) is the same without a built-in: the host
//! provides it, its table is part of the kernel's own (`grant::game`), and the
//! registry never asks who does.
//! The test built-in `probe`, behind the `probe` feature, exposes a package of
//! its own for the tests of the mechanism.

mod calls;
mod chain;
mod error;
pub mod game;
pub mod instances;
mod link;
#[cfg(feature = "probe")]
pub mod probe;

use wasmtime::component::{Component, InstancePre, Linker};

pub use calls::{HostCalls, Reply, Settled};
pub use chain::{Chain, ChainError};
pub(crate) use link::Link;

use crate::runtime::{SandboxError, State};

/// Links the adapter of every package this kernel carries.
pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    game::link(linker)?;
    instances::link(linker)?;
    #[cfg(feature = "probe")]
    probe::link(linker)?;
    Ok(())
}

/// Type-checks each extension point of a package that `component` exports, so a
/// malformed one fails the load instead of trapping per call.
pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    game::check_exports(component, pre)?;
    instances::check_exports(component, pre)?;
    #[cfg(feature = "probe")]
    probe::check_exports(component, pre)?;
    Ok(())
}
