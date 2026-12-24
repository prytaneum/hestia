use serde::Deserialize;

use crate::content::ContentError;
use crate::content::provider::{PackEntry, PackManifest, PackReference, ProviderId};
use crate::game::Side;
use crate::loader::LoaderKind;

pub(super) const INDEX: &str = "manifest.json";
const OVERRIDES: &str = "overrides";

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    minecraft: Game,
    name: String,
    #[serde(default)]
    version: String,
    files: Vec<File>,
    overrides: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Game {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<Loader>,
}

#[derive(Deserialize)]
struct Loader {
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Deserialize)]
struct File {
    #[serde(rename = "projectID")]
    project_id: u64,
    #[serde(rename = "fileID")]
    file_id: u64,
}

pub(super) fn read(manifest: &[u8], side: Side) -> Result<PackManifest, ContentError> {
    let manifest: Manifest = serde_json::from_slice(manifest)
        .map_err(|error| ContentError::NotAPack(format!("{INDEX}: {error}")))?;
    let loaders = &manifest.minecraft.mod_loaders;
    let loader = loaders
        .iter()
        .find(|loader| loader.primary)
        .or_else(|| loaders.first());
    let (loader, loader_version) = match loader.and_then(|loader| loader.id.split_once('-')) {
        Some((name, version)) => (
            name.parse()
                .map_err(|_| ContentError::NotAPack(manifest.name.clone()))?,
            Some(version.to_owned()),
        ),
        None => (LoaderKind::Vanilla, None),
    };
    Ok(PackManifest {
        name: manifest.name,
        version: manifest.version,
        game_version: manifest.minecraft.version,
        loader,
        loader_version,
        provider: ProviderId::CURSEFORGE,
        side,
        files: manifest
            .files
            .into_iter()
            .map(|file| {
                PackEntry::Project(PackReference {
                    project_id: file.project_id.to_string(),
                    version_id: file.file_id.to_string(),
                })
            })
            .collect(),
        overrides: vec![manifest.overrides.unwrap_or_else(|| OVERRIDES.to_owned())],
    })
}
