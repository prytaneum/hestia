use kernel::{Builtin, Descriptor};
use proto::naming::SERVERS_PLUGIN;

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
