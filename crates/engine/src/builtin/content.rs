use kernel::{Builtin, Descriptor};
use proto::naming::CONTENT_PLUGIN;

pub struct Content;

impl Builtin for Content {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: CONTENT_PLUGIN,
            name: "Content",
            provides: None,
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
