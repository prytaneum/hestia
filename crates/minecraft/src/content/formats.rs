use std::borrow::Cow;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use serde::Deserialize;
use zip::ZipArchive;

use super::worlds::LEVEL;
use super::{ContentError, ContentKind};
use crate::core::fs;

const PACK_META: &str = "pack.mcmeta";
const PACK_META_LIMIT: u64 = 1 << 20;
const ASSETS: &str = "assets/";
const DATA: &str = "data/";
const SHADERS: &str = "shaders/";
const WORLD_DEPTH: usize = 3;
const PLUGIN_MANIFESTS: [&str; 2] = ["plugin.yml", "paper-plugin.yml"];

#[derive(Deserialize)]
struct PackMeta {
    #[serde(default)]
    overlays: Option<Overlays>,
}

#[derive(Deserialize)]
struct Overlays {
    #[serde(default)]
    entries: Vec<Overlay>,
}

#[derive(Deserialize)]
struct Overlay {
    directory: String,
}

pub(crate) async fn classify(
    path: &Path,
    mod_manifests: &[&'static str],
    in_world: bool,
) -> Result<Option<ContentKind>, ContentError> {
    let owned = path.to_path_buf();
    let mod_manifests = mod_manifests.to_vec();
    fs::blocking(move || {
        let Some(mut archive) = open(&owned)? else {
            return Ok(None);
        };
        let entries = names(&archive);
        let has = |name: &str| entries.iter().any(|entry| entry == name);
        let under = |prefix: &str| entries.iter().any(|entry| entry.starts_with(prefix));
        Ok(if mod_manifests.iter().any(|name| has(name)) {
            Some(ContentKind::Mod)
        } else if has(PACK_META) {
            Some(pack_kind(&entries, &pack_roots(&mut archive), in_world))
        } else if entries.iter().any(|entry| is_level(entry)) {
            Some(ContentKind::World)
        } else if under(SHADERS) {
            Some(ContentKind::ShaderPack)
        } else {
            None
        })
    })
    .await
}

pub(crate) async fn classify_jar(
    path: &Path,
    expected: ContentKind,
    mod_manifests: &[&'static str],
) -> Result<Option<ContentKind>, ContentError> {
    let owned = path.to_path_buf();
    let mod_manifests = mod_manifests.to_vec();
    fs::blocking(move || {
        let Some(archive) = open(&owned)? else {
            return Ok(None);
        };
        let entries = names(&archive);
        let any = |manifests: &[&str]| {
            entries
                .iter()
                .any(|entry| manifests.contains(&entry.as_str()))
        };
        Ok(Some(match (any(&mod_manifests), any(&PLUGIN_MANIFESTS)) {
            (true, false) => ContentKind::Mod,
            (false, true) => ContentKind::Plugin,
            _ => expected,
        }))
    })
    .await
}

fn open(path: &Path) -> Result<Option<ZipArchive<BufReader<File>>>, ContentError> {
    let file = File::open(path).map_err(ContentError::io(path))?;
    Ok(ZipArchive::new(BufReader::new(file)).ok())
}

fn names<R: Read + std::io::Seek>(archive: &ZipArchive<R>) -> Vec<String> {
    archive
        .file_names()
        .filter_map(Result::ok)
        .map(Cow::into_owned)
        .collect()
}

fn pack_roots<R: Read + std::io::Seek>(archive: &mut ZipArchive<R>) -> Vec<String> {
    let mut roots = vec![String::new()];
    let Ok(entry) = archive.by_name(PACK_META) else {
        return roots;
    };
    let meta: Option<PackMeta> = serde_json::from_reader(entry.take(PACK_META_LIMIT)).ok();
    if let Some(overlays) = meta.and_then(|meta| meta.overlays) {
        roots.extend(
            overlays
                .entries
                .into_iter()
                .map(|overlay| format!("{}/", overlay.directory.trim_end_matches('/'))),
        );
    }
    roots
}

fn pack_kind(entries: &[String], roots: &[String], in_world: bool) -> ContentKind {
    let contains = |dir: &str| {
        roots.iter().any(|root| {
            let prefix = format!("{root}{dir}");
            entries.iter().any(|entry| entry.starts_with(&prefix))
        })
    };
    match (contains(ASSETS), contains(DATA)) {
        (true, false) => ContentKind::ResourcePack,
        (false, true) => ContentKind::DataPack,
        _ if in_world => ContentKind::DataPack,
        _ => ContentKind::ResourcePack,
    }
}

fn is_level(entry: &str) -> bool {
    entry.rsplit('/').next() == Some(LEVEL) && entry.split('/').count() <= WORLD_DEPTH
}
