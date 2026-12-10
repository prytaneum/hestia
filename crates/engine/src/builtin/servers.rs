use host::{Builtin, Descriptor};
use kernel::grant::tables::servers;
use proto::naming::SERVERS_PLUGIN;

pub struct Servers;

impl Builtin for Servers {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: SERVERS_PLUGIN,
            name: "Servers",
            summary: "Host Java and Bedrock servers that keep running when you close Hestia",
            readme: include_str!("assets/servers.md"),
            icon: Some(include_bytes!("assets/servers.png")),
            provides: Some(servers::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
