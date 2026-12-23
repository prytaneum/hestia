use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::importer::bare;
use crate::core::fs;
use crate::instance::icon::read_png;
use crate::instance::import::Candidate;
use crate::loader::LoaderKind;

const FILE: &str = "minecraftinstance.json";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Installed {
    name: Option<String>,
    game_version: String,
    base_mod_loader: Option<ModLoader>,
    profile_image_path: Option<PathBuf>,
}

#[derive(Deserialize)]
struct ModLoader {
    name: String,
}

pub(super) async fn read(dir: &Path) -> Option<Candidate> {
    let installed: Installed = fs::read_json(&dir.join(FILE)).await?;
    let base = bare(dir);
    let game = installed.game_version;
    let (loader, loader_name, loader_version) = match installed.base_mod_loader {
        None => (
            Some(LoaderKind::Vanilla),
            LoaderKind::Vanilla.to_string(),
            None,
        ),
        Some(ModLoader { name }) => match parse(&name, &game) {
            Some((loader, version)) => (Some(loader), loader.to_string(), Some(version)),
            None => (None, name, None),
        },
    };
    let icon = match installed.profile_image_path {
        Some(path) => read_png(&path).await,
        None => None,
    };
    Some(Candidate {
        name: installed
            .name
            .filter(|name| !name.trim().is_empty())
            .unwrap_or(base.name),
        game_version: Some(game),
        loader,
        loader_name: Some(loader_name),
        loader_version,
        icon,
        ..base
    })
}

fn parse(id: &str, game: &str) -> Option<(LoaderKind, String)> {
    let (loader, version) = id.split_once('-')?;
    let version = version.strip_prefix(&format!("{game}-")).unwrap_or(version);
    let version = version.strip_suffix(&format!("-{game}")).unwrap_or(version);
    Some((loader.parse().ok()?, version.to_owned()))
}
