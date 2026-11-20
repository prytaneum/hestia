use wasmtime::component::{Component, InstancePre};

use super::bindings::exports::hestia::servers::{
    before_server_start, on_server_changed, on_server_ready, on_server_started, on_server_stopped,
};
use super::events::{ON_SERVER_CHANGED, ON_SERVER_READY, ON_SERVER_STARTED, ON_SERVER_STOPPED};
use super::hook::BEFORE_SERVER_START;
use crate::runtime::{SandboxError, State};

pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    let exports = |interface: &str| component.get_export_index(None, interface).is_some();
    if exports(BEFORE_SERVER_START) {
        before_server_start::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exports(ON_SERVER_STARTED) {
        on_server_started::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exports(ON_SERVER_READY) {
        on_server_ready::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exports(ON_SERVER_STOPPED) {
        on_server_stopped::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exports(ON_SERVER_CHANGED) {
        on_server_changed::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    Ok(())
}
