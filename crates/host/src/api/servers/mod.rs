pub(super) mod bindings;
mod convert;
mod events;
mod hook;
mod host;
mod tasks;

use wasmtime::component::{Component, InstancePre};

pub use super::reason::Vetoed;
use bindings::exports::hestia::servers::{
    before_server_start, on_server_changed, on_server_ready, on_server_started, on_server_stopped,
};
pub use hook::Hooked;
pub(crate) use host::link;

use crate::runtime::{guest_export, SandboxError, State};

pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    guest_export(
        component,
        hook::BEFORE_SERVER_START,
        pre,
        before_server_start::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::ON_SERVER_STARTED,
        pre,
        on_server_started::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::ON_SERVER_READY,
        pre,
        on_server_ready::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::ON_SERVER_STOPPED,
        pre,
        on_server_stopped::GuestIndices::new,
    )?;
    guest_export(
        component,
        events::ON_SERVER_CHANGED,
        pre,
        on_server_changed::GuestIndices::new,
    )?;
    Ok(())
}
