mod calls;
mod chain;
mod error;
pub mod game;
pub mod instances;
mod link;
#[cfg(feature = "probe")]
pub mod probe;
mod reason;
pub mod servers;

use wasmtime::component::{Component, InstancePre, Linker};

pub use calls::{HostCalls, Reply, Settled};
pub use chain::{Chain, ChainError};
pub(crate) use link::Link;

use crate::runtime::{SandboxError, State};

pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    game::link(linker)?;
    instances::link(linker)?;
    servers::link(linker)?;
    #[cfg(feature = "probe")]
    probe::link(linker)?;
    Ok(())
}

pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    game::check_exports(component, pre)?;
    instances::check_exports(component, pre)?;
    servers::check_exports(component, pre)?;
    #[cfg(feature = "probe")]
    probe::check_exports(component, pre)?;
    Ok(())
}
