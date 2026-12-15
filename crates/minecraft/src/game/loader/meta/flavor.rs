use crate::game::LoaderKind;

pub(in crate::game::loader) trait Flavor: Send + Sync + 'static {
    const KIND: LoaderKind;
    const PATH: &'static str;
}

pub(in crate::game::loader) struct Fabric;
pub(in crate::game::loader) struct Quilt;
pub(in crate::game::loader) struct Forge;
pub(in crate::game::loader) struct NeoForge;

impl Flavor for Fabric {
    const KIND: LoaderKind = LoaderKind::Fabric;
    const PATH: &'static str = "fabric/v0";
}

impl Flavor for Quilt {
    const KIND: LoaderKind = LoaderKind::Quilt;
    const PATH: &'static str = "quilt/v1";
}

impl Flavor for Forge {
    const KIND: LoaderKind = LoaderKind::Forge;
    const PATH: &'static str = "forge/v0";
}

impl Flavor for NeoForge {
    const KIND: LoaderKind = LoaderKind::NeoForge;
    const PATH: &'static str = "neo/v0";
}
