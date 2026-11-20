use kernel::{instances, Builtin, Descriptor, Table};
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

    fn table(&self) -> Option<Table> {
        Some(instances::table())
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
