#[cfg(feature = "sandbox")]
mod call;
#[cfg(feature = "sandbox")]
mod calls;
#[cfg(feature = "sandbox")]
mod chain;
#[cfg(feature = "sandbox")]
pub mod content;
#[cfg(feature = "sandbox")]
mod dispatch;
#[cfg(feature = "sandbox")]
mod error;
#[cfg(feature = "sandbox")]
pub mod game;
#[cfg(feature = "sandbox")]
pub mod instances;
#[cfg(feature = "sandbox")]
mod link;
#[cfg(feature = "probe")]
pub mod probe;
#[cfg(feature = "sandbox")]
pub(crate) mod reason;
#[cfg(feature = "sandbox")]
pub mod servers;

#[cfg(feature = "sandbox")]
use wasmtime::component::{Component, InstancePre, Linker};

#[cfg(feature = "sandbox")]
pub use calls::{HostCalls, Reply, Settled};
#[cfg(feature = "sandbox")]
pub use chain::{Chain, ChainError};
#[cfg(feature = "sandbox")]
pub(crate) use dispatch::dispatch;
#[cfg(feature = "sandbox")]
pub(crate) use link::{Link, Long};

#[cfg(feature = "sandbox")]
use crate::runtime::{SandboxError, State};

#[cfg(feature = "sandbox")]
pub(crate) fn link(linker: &mut Linker<State>) -> Result<(), SandboxError> {
    game::link(linker)?;
    instances::link(linker)?;
    servers::link(linker)?;
    content::link(linker)?;
    #[cfg(feature = "probe")]
    probe::link(linker)?;
    Ok(())
}

#[cfg(feature = "sandbox")]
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
