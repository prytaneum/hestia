#[cfg(feature = "sandbox")]
mod bindings;
#[cfg(feature = "sandbox")]
mod changed;
#[cfg(feature = "sandbox")]
mod convert;
#[cfg(feature = "sandbox")]
mod exports;
#[cfg(feature = "sandbox")]
mod guard;
#[cfg(feature = "sandbox")]
mod host;
#[cfg(feature = "sandbox")]
mod records;
mod table;

#[cfg(feature = "sandbox")]
use wasmtime::component::{Component, InstancePre};

#[cfg(feature = "sandbox")]
use bindings::exports::hestia::content::{before_content_install, on_content_changed};
#[cfg(feature = "sandbox")]
pub use changed::ON_CONTENT_CHANGED;
#[cfg(feature = "sandbox")]
pub(crate) use exports::check_exports as check_provider_exports;
#[cfg(feature = "sandbox")]
pub(crate) use exports::{ContentOp, Contented, PackOp, Packed};
#[cfg(feature = "sandbox")]
pub use exports::{CONTENT_PROVIDER, PACK_PROVIDER};
#[cfg(feature = "sandbox")]
pub use guard::{Guarded, InstallCheck, Said, BEFORE_CONTENT_INSTALL};
#[cfg(feature = "sandbox")]
pub(crate) use host::link;
#[cfg(feature = "sandbox")]
pub use records::{PackDecl, SourceDecl, UrlRef};
pub use table::{table, PACKAGE};
#[cfg(feature = "sandbox")]
pub(crate) use table::{PACK, PROVIDE};

#[cfg(feature = "sandbox")]
use crate::runtime::{SandboxError, State};

#[cfg(feature = "sandbox")]
pub(crate) fn check_exports(
    component: &Component,
    pre: &InstancePre<State>,
) -> Result<(), SandboxError> {
    check_provider_exports(component, pre)?;
    let exported = |interface| component.get_export_index(None, interface).is_some();
    if exported(BEFORE_CONTENT_INSTALL) {
        before_content_install::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    if exported(ON_CONTENT_CHANGED) {
        on_content_changed::GuestIndices::new(pre).map_err(SandboxError::Load)?;
    }
    Ok(())
}
