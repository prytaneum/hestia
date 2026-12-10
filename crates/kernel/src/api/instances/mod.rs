#[cfg(feature = "sandbox")]
pub(super) mod bindings;
#[cfg(feature = "sandbox")]
mod convert;
#[cfg(feature = "sandbox")]
mod events;
#[cfg(feature = "sandbox")]
mod hook;
#[cfg(feature = "sandbox")]
mod host;
mod table;

#[cfg(feature = "sandbox")]
use wasmtime::component::{Component, InstancePre};

#[cfg(feature = "sandbox")]
pub use super::reason::Vetoed;
#[cfg(feature = "sandbox")]
use bindings::exports::hestia::instances::{
    before_launch, on_instance_changed, on_instance_exited, on_instance_launched,
};
#[cfg(feature = "sandbox")]
pub use hook::{Hooked, Wrapper};
#[cfg(feature = "sandbox")]
pub(crate) use host::link;
pub use table::{table, PACKAGE};

#[cfg(feature = "sandbox")]
use crate::runtime::{SandboxError, State};

#[cfg(feature = "sandbox")]
pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    let exported = |interface| component.get_export_index(None, interface).is_some();
    if exported(hook::BEFORE_LAUNCH) {
        before_launch::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(events::LAUNCHED) {
        on_instance_launched::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(events::EXITED) {
        on_instance_exited::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(events::CHANGED) {
        on_instance_changed::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    Ok(())
}
