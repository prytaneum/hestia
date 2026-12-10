use host::{Builtin, Descriptor};
use kernel::grant::tables::instances;
use proto::naming::INSTANCES_PLUGIN;

pub struct Instances;

impl Builtin for Instances {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: INSTANCES_PLUGIN,
            name: "Instances",
            summary: "Play Minecraft, each instance with its own version, worlds and settings",
            readme: include_str!("assets/instances.md"),
            icon: Some(include_bytes!("assets/instances.png")),
            provides: Some(instances::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
