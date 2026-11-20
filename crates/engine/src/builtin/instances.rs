use kernel::{instances, Builtin, Descriptor, Table};
use proto::naming::INSTANCES_PLUGIN;

/// Owns the `instances` channels and the `hestia:instances` package. Its work
/// lives in the engine's own modules, so being enabled needs nothing
/// registered; disabling it only closes its channels.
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
