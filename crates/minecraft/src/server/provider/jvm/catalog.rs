use std::sync::Arc;

use super::{Forge, JvmHost, JvmToolkit, Knot, Paper, Purpur, Vanilla};
use crate::loader::LoaderKind;
use crate::server::properties::PropertiesFiles;
use crate::server::provider::ServerProvider;

pub(in crate::server::provider) fn providers(
    toolkit: JvmToolkit,
    properties: Arc<PropertiesFiles>,
) -> Vec<Box<dyn ServerProvider>> {
    let host = Arc::new(JvmHost::new(toolkit, properties));
    vec![
        Box::new(Vanilla::new(host.clone())),
        Box::new(Paper::new(
            "paper",
            &["paper", "spigot", "bukkit"],
            host.clone(),
        )),
        Box::new(Paper::new("folia", &["folia"], host.clone())),
        Box::new(Purpur::new(host.clone())),
        Box::new(Knot::new(
            LoaderKind::Fabric,
            "https://meta.fabricmc.net/v2",
            host.clone(),
        )),
        Box::new(Knot::new(
            LoaderKind::Quilt,
            "https://meta.quiltmc.org/v3",
            host.clone(),
        )),
        Box::new(Forge::new(
            LoaderKind::Forge,
            "net.minecraftforge",
            "https://maven.minecraftforge.net",
            host.clone(),
        )),
        Box::new(Forge::new(
            LoaderKind::NeoForge,
            "net.neoforged",
            "https://maven.neoforged.net/releases",
            host,
        )),
    ]
}
