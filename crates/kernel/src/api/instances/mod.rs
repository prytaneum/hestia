//! `hestia:instances`, the package of the `instances` built-in: reading,
//! managing and launching instances, the `before-launch` hook that adjusts a
//! launch from the allowlist, and the events of an instance. The built-in
//! implements `Builtin::table` with [`table`].

mod bindings;
mod convert;
mod events;
mod hook;
mod host;
mod table;

use wasmtime::component::{Component, InstancePre};

use bindings::exports::hestia::instances::{
    before_launch, on_instance_changed, on_instance_exited, on_instance_launched,
};
pub use hook::{Hooked, Vetoed, Wrapper};
pub(crate) use host::link;
pub use table::{table, LAUNCH, MANAGE, PACKAGE, PATCH, READ, VERSION};

use crate::runtime::{SandboxError, State};

/// An export of the wrong type fails the load, not each call.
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
