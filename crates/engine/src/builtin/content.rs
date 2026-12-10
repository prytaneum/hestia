use host::{Builtin, Descriptor};
use kernel::grant::tables::content;
use proto::naming::CONTENT_PLUGIN;

pub struct Content;

impl Builtin for Content {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: CONTENT_PLUGIN,
            name: "Content",
            summary: "Mods, resource packs, shaders, datapacks and modpacks for your entries",
            readme: include_str!("assets/content.md"),
            icon: Some(include_bytes!("assets/content.png")),
            provides: Some(content::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}
