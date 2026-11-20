use kernel::{Builtin, Descriptor};
use proto::naming::CONTENT_PLUGIN;

/// Owns the `content` channels. Its work lives in the engine's own modules, so
/// being enabled needs nothing registered; disabling it only closes its channels.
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
