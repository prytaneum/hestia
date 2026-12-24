use std::collections::HashMap;

use serde::Deserialize;

use super::provider::UNSUPPORTED;
use crate::content::ContentError;
use crate::content::provider::{PackEntry, PackManifest, ProviderId};
use crate::game::Side;
use crate::loader::LoaderKind;

pub(super) const INDEX: &str = "modrinth.index.json";
const GAME: &str = "minecraft";
const LOADERS: [(&str, LoaderKind); 4] = [
    ("fabric-loader", LoaderKind::Fabric),
    ("quilt-loader", LoaderKind::Quilt),
    ("forge", LoaderKind::Forge),
    ("neoforge", LoaderKind::NeoForge),
];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Index {
    name: String,
    version_id: String,
    files: Vec<File>,
    dependencies: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    path: String,
    hashes: Hashes,
    env: Option<Env>,
    downloads: Vec<String>,
    file_size: u64,
}

#[derive(Deserialize)]
struct Hashes {
    sha1: Option<String>,
}

#[derive(Deserialize)]
struct Env {
    client: String,
    #[serde(default)]
    server: String,
}

impl Env {
    fn runs_on(&self, side: Side) -> bool {
        let support = match side {
            Side::Client => &self.client,
            Side::Server => &self.server,
        };
        support != UNSUPPORTED
    }
}

pub(super) fn read(index: &[u8], side: Side) -> Result<PackManifest, ContentError> {
    let index: Index = serde_json::from_slice(index)
        .map_err(|error| ContentError::NotAPack(format!("{INDEX}: {error}")))?;
    let game_version = index
        .dependencies
        .get(GAME)
        .cloned()
        .ok_or_else(|| ContentError::NotAPack(index.name.clone()))?;
    let (loader, loader_version) = LOADERS
        .into_iter()
        .find_map(|(key, loader)| Some((loader, Some(index.dependencies.get(key)?.clone()))))
        .unwrap_or((LoaderKind::Vanilla, None));
    let files = index
        .files
        .into_iter()
        .filter(|file| file.env.as_ref().is_none_or(|env| env.runs_on(side)))
        .filter_map(|file| {
            Some(PackEntry::File {
                url: file.downloads.into_iter().next()?,
                path: file.path,
                sha1: file.hashes.sha1,
                size: file.file_size,
            })
        })
        .collect();
    Ok(PackManifest {
        name: index.name,
        version: index.version_id,
        game_version,
        loader,
        loader_version,
        provider: ProviderId::MODRINTH,
        side,
        files,
        overrides: vec!["overrides".to_owned(), format!("{side}-overrides")],
    })
}
