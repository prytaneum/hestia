use kernel::{instances, Builtin, Descriptor};
use proto::naming::INSTANCES_PLUGIN;

pub struct Instances;

impl Builtin for Instances {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: INSTANCES_PLUGIN,
            name: "Instances",
            provides: Some(instances::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
