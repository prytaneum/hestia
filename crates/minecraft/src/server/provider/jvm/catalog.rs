use std::sync::Arc;

use super::{Forge, JvmHost, JvmToolkit, Knot, Paper, Purpur, Startup, Vanilla};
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
            "Paper",
            &["paper", "spigot", "bukkit"],
            Startup::bukkit("Paper").replacing_bukkits(),
            host.clone(),
        )),
        Box::new(Paper::new(
            "folia",
            "Folia",
            &["folia"],
            Startup::bukkit("Folia"),
            host.clone(),
        )),
        Box::new(Purpur::new(host.clone())),
        Box::new(Knot::new(
            LoaderKind::Fabric,
            "Fabric",
            "https://meta.fabricmc.net/v2",
            host.clone(),
        )),
        Box::new(Knot::new(
            LoaderKind::Quilt,
            "Quilt",
            "https://meta.quiltmc.org/v3",
            host.clone(),
        )),
        Box::new(Forge::new(
            LoaderKind::Forge,
            "Forge",
            "net.minecraftforge",
            "https://maven.minecraftforge.net",
            host.clone(),
        )),
        Box::new(Forge::new(
            LoaderKind::NeoForge,
            "NeoForge",
            "net.neoforged",
            "https://maven.neoforged.net/releases",
            host,
        )),
    ]
}
