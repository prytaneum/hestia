use std::fmt::Write;

use async_trait::async_trait;
use serde::Serialize;

use super::archive::Archive;
use super::context::ExportContext;
use super::exporter::Exporter;
use crate::content::ProviderId;
use crate::core::ini::escape;
use crate::instance::InstanceError;
use crate::loader::{LoaderKind, short_version};

const GAME_DIR: &str = ".minecraft";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Pack {
    components: Vec<Component>,
    format_version: u32,
}

#[derive(Serialize)]
struct Component {
    uid: &'static str,
    version: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    important: bool,
}

pub(super) struct Prism;

#[async_trait]
impl Exporter for Prism {
    fn id(&self) -> &str {
        "prism"
    }

    fn name(&self) -> &str {
        "Prism Launcher"
    }

    fn extension(&self) -> &str {
        "zip"
    }

    async fn plan(&self, context: &ExportContext<'_>) -> Result<Archive, InstanceError> {
        let instance = context.instance;
        let icon_key = format!("hestia_{}", instance.id.simple());
        let mut cfg = String::from("[General]\nConfigVersion=1.3\nInstanceType=OneSix\n");
        let mut line = |key: &str, value: &str| {
            let _ = writeln!(cfg, "{key}={}", escape(value));
        };
        line("name", &instance.name);
        if context.icon.is_some() {
            line("iconKey", &icon_key);
        }
        if let Some(memory) = instance.memory_max {
            line("OverrideMemory", "true");
            line("MaxMemAlloc", &memory.to_string());
        }
        if let Some(args) = &instance.jvm_args {
            line("OverrideJavaArgs", "true");
            line("JvmArgs", &args.join(" "));
        }
        if let Some(resolution) = instance.resolution {
            line("OverrideWindow", "true");
            line("MinecraftWinWidth", &resolution.width.to_string());
            line("MinecraftWinHeight", &resolution.height.to_string());
        }
        if let Some(pack) = context.pack
            && let (Some(provider), Some(project), Some(version)) =
                (&pack.provider, &pack.project_id, &pack.version_id)
            && let Some(kind) = managed_type(provider)
        {
            line("ManagedPack", "true");
            line("ManagedPackType", kind);
            line("ManagedPackID", project);
            line("ManagedPackVersionID", version);
            line("ManagedPackName", &pack.name);
            line("ManagedPackVersionName", &pack.version);
        }
        let mut components = vec![Component {
            uid: "net.minecraft",
            version: instance.game_version.clone(),
            important: true,
        }];
        if let (Some(uid), Some(version)) = (loader_uid(instance.loader), &instance.loader_version)
        {
            components.push(Component {
                uid,
                version: short_version(&instance.game_version, version).to_owned(),
                important: false,
            });
        }
        let pack = serde_json::to_vec_pretty(&Pack {
            components,
            format_version: 1,
        })
        .map_err(|error| InstanceError::Internal(error.to_string()))?;

        let mut archive = Archive::default();
        archive.entry("instance.cfg", cfg.into_bytes());
        archive.entry("mmc-pack.json", pack);
        if let Some(icon) = context.icon {
            archive.entry(&format!("{icon_key}.png"), icon.to_vec());
        }
        for (path, size) in context.files {
            archive.file(context.root, path, *size, GAME_DIR);
        }
        Ok(archive)
    }
}

fn loader_uid(loader: LoaderKind) -> Option<&'static str> {
    match loader {
        LoaderKind::Vanilla => None,
        LoaderKind::Fabric => Some("net.fabricmc.fabric-loader"),
        LoaderKind::Quilt => Some("org.quiltmc.quilt-loader"),
        LoaderKind::Forge => Some("net.minecraftforge"),
        LoaderKind::NeoForge => Some("net.neoforged"),
    }
}

fn managed_type(provider: &ProviderId) -> Option<&'static str> {
    if *provider == ProviderId::MODRINTH {
        Some("modrinth")
    } else if *provider == ProviderId::CURSEFORGE {
        Some("flame")
    } else {
        None
    }
}
