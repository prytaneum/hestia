pub(super) mod bindings;
mod convert;
mod events;
mod hook;
mod host;

use wasmtime::component::{Component, InstancePre};

pub use super::reason::Vetoed;
use bindings::exports::hestia::instances::{
    before_launch, on_instance_changed, on_instance_exited, on_instance_launched,
};
pub use hook::{Hooked, Wrapper};
pub(crate) use host::link;

use crate::runtime::{guest_export, SandboxError, State};

pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    guest_export(
        component,
        hook::BEFORE_LAUNCH,
        pre,
        before_launch::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::LAUNCHED,
        pre,
        on_instance_launched::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::EXITED,
        pre,
        on_instance_exited::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::CHANGED,
        pre,
        on_instance_changed::GuestIndices::new,
    )?;
    Ok(())
}
