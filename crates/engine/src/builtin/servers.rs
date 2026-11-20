use kernel::{servers, Builtin, Descriptor, Table};
use proto::naming::SERVERS_PLUGIN;

pub struct Servers;

impl Builtin for Servers {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: SERVERS_PLUGIN,
            name: "Servers",
            provides: Some(servers::PACKAGE),
            requires: &[],
        }
    }

    fn table(&self) -> Option<Table> {
        Some(servers::table())
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
