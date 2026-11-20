use kernel::{Builtin, Descriptor};
use proto::naming::SERVERS_PLUGIN;

/// Owns the `servers` channels. Its work lives in the engine's own modules, so
/// being enabled needs nothing registered; disabling it only closes its channels.
pub struct Servers;

impl Builtin for Servers {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: SERVERS_PLUGIN,
            name: "Servers",
            provides: None,
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
