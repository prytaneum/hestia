#[cfg(feature = "sandbox")]
mod call;
#[cfg(feature = "sandbox")]
mod calls;
#[cfg(feature = "sandbox")]
mod chain;
pub mod content;
#[cfg(feature = "sandbox")]
mod dispatch;
#[cfg(feature = "sandbox")]
mod error;
#[cfg(feature = "sandbox")]
pub mod game;
pub mod instances;
#[cfg(feature = "sandbox")]
mod link;
#[cfg(feature = "probe")]
pub mod probe;
#[cfg(feature = "sandbox")]
pub(crate) mod reason;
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
pub use dispatch::dispatches;
#[cfg(feature = "sandbox")]
pub(crate) use link::{Link, Long};

#[cfg(feature = "sandbox")]
use crate::runtime::{SandboxError, State};
use crate::Table;

pub(crate) fn tables() -> Vec<(&'static str, Table)> {
    #[allow(unused_mut)]
    let mut tables = vec![
        (instances::PACKAGE, instances::table()),
        (servers::PACKAGE, servers::table()),
        (content::PACKAGE, content::table()),
    ];
    #[cfg(feature = "probe")]
    tables.push((probe::PACKAGE, probe::table()));
    tables
}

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
