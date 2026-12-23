use std::collections::HashMap;

use serde::Deserialize;

use crate::content::{InstallRequest, ProviderId};
use crate::core::ini;
use crate::instance::import::{Candidate, ImportFiles};
use crate::launch::client::Resolution;
use crate::loader::LoaderKind;

const IGNORED: &[&str] = &[
    "org.lwjgl",
    "org.lwjgl3",
    "net.fabricmc.intermediary",
    "org.quiltmc.hashed",
];

#[derive(Deserialize)]
struct Pack {
    components: Vec<Component>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Component {
    uid: String,
    version: Option<String>,
    cached_version: Option<String>,
    cached_name: Option<String>,
}

pub(super) struct Parsed {
    pub candidate: Candidate,
    pub icon_key: Option<String>,
}

pub(super) fn parse(folder: String, cfg: &str, pack: &[u8], files: ImportFiles) -> Option<Parsed> {
    let cfg = ini::parse(cfg);
    let pack: Pack = serde_json::from_slice(pack).ok()?;
    let mut game_version = None;
    let mut loader = Some(LoaderKind::Vanilla);
    let mut loader_name = String::from("Vanilla");
    let mut loader_version = None;
    let mut unsupported = None;
    for component in pack.components {
        let version = component.version.or(component.cached_version);
        let kind = match component.uid.as_str() {
            "net.minecraft" => {
                game_version = version;
                continue;
            }
            "net.fabricmc.fabric-loader" => LoaderKind::Fabric,
            "org.quiltmc.quilt-loader" => LoaderKind::Quilt,
            "net.minecraftforge" => LoaderKind::Forge,
            "net.neoforged" => LoaderKind::NeoForge,
            uid if IGNORED.contains(&uid) => continue,
            _ => {
                unsupported.get_or_insert(component.cached_name.unwrap_or(component.uid));
                continue;
            }
        };
        loader = Some(kind);
        loader_name = component.cached_name.unwrap_or_else(|| kind.to_string());
        loader_version = version;
    }
    if let Some(name) = unsupported {
        loader = None;
        loader_name = name;
        loader_version = None;
    }
    let enabled = |key: &str| flag(&cfg, key);
    let number = |key: &str| cfg.get(key).and_then(|value| value.parse::<u32>().ok());
    Some(Parsed {
        candidate: Candidate {
            name: cfg
                .get("name")
                .filter(|name| !name.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| folder.clone()),
            folder,
            game_version: Some(game_version?),
            loader,
            loader_name: Some(loader_name),
            loader_version,
            icon: None,
            memory_max: enabled("OverrideMemory")
                .then(|| number("MaxMemAlloc"))
                .flatten(),
            jvm_args: enabled("OverrideJavaArgs")
                .then(|| cfg.get("JvmArgs"))
                .flatten()
                .map(|args| {
                    args.split_whitespace()
                        .map(str::to_owned)
                        .collect::<Vec<_>>()
                })
                .filter(|args| !args.is_empty()),
            resolution: enabled("OverrideWindow")
                .then(|| {
                    Some(Resolution {
                        width: number("MinecraftWinWidth")?,
                        height: number("MinecraftWinHeight")?,
                    })
                })
                .flatten(),
            pack: managed(&cfg),
            files,
        },
        icon_key: cfg.get("iconKey").filter(|key| !key.is_empty()).cloned(),
    })
}

fn managed(cfg: &HashMap<String, String>) -> Option<InstallRequest> {
    if !flag(cfg, "ManagedPack") {
        return None;
    }
    let provider = match cfg.get("ManagedPackType")?.as_str() {
        "modrinth" => ProviderId::MODRINTH,
        "flame" => ProviderId::CURSEFORGE,
        _ => return None,
    };
    let present = |key: &str| cfg.get(key).filter(|value| !value.is_empty()).cloned();
    Some(InstallRequest {
        provider,
        project_id: present("ManagedPackID")?,
        version_id: Some(present("ManagedPackVersionID")?),
    })
}

fn flag(cfg: &HashMap<String, String>, key: &str) -> bool {
    cfg.get(key).is_some_and(|value| value == "true")
}
