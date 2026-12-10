#[macro_use]
mod macros;

mod calls;
mod chain;
pub mod content;
mod dispatch;
mod error;
pub mod game;
pub mod instances;
mod link;
mod marshal;
#[cfg(feature = "probe")]
pub mod probe;
pub(crate) mod reason;
pub mod servers;

use wasmtime::component::{Component, InstancePre, Linker};

pub use calls::{HostCalls, Reply, Settled};
pub use chain::{Chain, ChainError};
pub(crate) use dispatch::dispatch;
pub(crate) use link::{Link, Long};

use crate::runtime::{SandboxError, State};

pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    game::link(linker)?;
    instances::link(linker)?;
    servers::link(linker)?;
    content::link(linker)?;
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
    content::check_exports(component, pre)?;
    #[cfg(feature = "probe")]
    probe::check_exports(component, pre)?;
    Ok(())
}
