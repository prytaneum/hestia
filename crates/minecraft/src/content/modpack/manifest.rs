use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek};
use std::path::Path;

use serde::Deserialize;
use zip::ZipArchive;

use crate::content::ContentError;
use crate::content::provider::PackFileRef;
use crate::core::fs;
use crate::game::Side;
use crate::loader::LoaderKind;

const MODRINTH_INDEX: &str = "modrinth.index.json";
const CURSEFORGE_MANIFEST: &str = "manifest.json";
const UNSUPPORTED: &str = "unsupported";

#[derive(Debug, Clone)]
pub struct PackManifest {
    pub name: String,
    pub version: String,
    pub game_version: String,
    pub loader: LoaderKind,
    pub loader_version: Option<String>,
    pub(crate) side: Side,
    pub(crate) files: Vec<PackEntry>,
    pub(crate) overrides: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) enum PackEntry {
    Direct {
        path: String,
        url: String,
        sha1: Option<String>,
        size: u64,
    },
    CurseForge(PackFileRef),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModrinthIndex {
    name: String,
    version_id: String,
    files: Vec<ModrinthFile>,
    dependencies: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModrinthFile {
    path: String,
    hashes: ModrinthHashes,
    env: Option<ModrinthEnv>,
    downloads: Vec<String>,
    file_size: u64,
}

#[derive(Deserialize)]
struct ModrinthHashes {
    sha1: Option<String>,
}

#[derive(Deserialize)]
struct ModrinthEnv {
    client: String,
    #[serde(default)]
    server: String,
}

impl ModrinthEnv {
    fn runs_on(&self, side: Side) -> bool {
        let support = match side {
            Side::Client => &self.client,
            Side::Server => &self.server,
        };
        support != UNSUPPORTED
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeManifest {
    minecraft: CurseForgeGame,
    name: String,
    #[serde(default)]
    version: String,
    files: Vec<CurseForgeFile>,
    overrides: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CurseForgeGame {
    version: String,
    #[serde(default)]
    mod_loaders: Vec<CurseForgeLoader>,
}

#[derive(Deserialize)]
struct CurseForgeLoader {
    id: String,
    #[serde(default)]
    primary: bool,
}

#[derive(Deserialize)]
struct CurseForgeFile {
    #[serde(rename = "projectID")]
    project_id: u64,
    #[serde(rename = "fileID")]
    file_id: u64,
}

pub(super) async fn read(archive: &Path, side: Side) -> Result<PackManifest, ContentError> {
    let path = archive.to_path_buf();
    fs::blocking(move || {
        let not_a_pack = || {
            ContentError::NotAPack(
                path.file_name()
                    .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
            )
        };
        let file = File::open(&path).map_err(ContentError::io(&path))?;
        let mut zip = ZipArchive::new(BufReader::new(file)).map_err(|_| not_a_pack())?;
        if let Some(index) = parse::<ModrinthIndex>(&mut zip, MODRINTH_INDEX) {
            return modrinth(index?, side).ok_or_else(not_a_pack);
        }
        if let Some(manifest) = parse::<CurseForgeManifest>(&mut zip, CURSEFORGE_MANIFEST) {
            return curseforge(manifest?, side).ok_or_else(not_a_pack);
        }
        Err(not_a_pack())
    })
    .await
}

fn parse<T: for<'de> Deserialize<'de>>(
    zip: &mut ZipArchive<impl Read + Seek>,
    name: &str,
) -> Option<Result<T, ContentError>> {
    let entry = zip.by_name(name).ok()?;
    Some(
        serde_json::from_reader(entry)
            .map_err(|error| ContentError::NotAPack(format!("{name}: {error}"))),
    )
}

fn modrinth(index: ModrinthIndex, side: Side) -> Option<PackManifest> {
    let game_version = index.dependencies.get("minecraft")?.clone();
    let (loader, loader_version) = [
        ("fabric-loader", LoaderKind::Fabric),
        ("quilt-loader", LoaderKind::Quilt),
        ("forge", LoaderKind::Forge),
        ("neoforge", LoaderKind::NeoForge),
    ]
    .into_iter()
    .find_map(|(key, loader)| Some((loader, Some(index.dependencies.get(key)?.clone()))))
    .unwrap_or((LoaderKind::Vanilla, None));
    let files = index
        .files
        .into_iter()
        .filter(|file| file.env.as_ref().is_none_or(|env| env.runs_on(side)))
        .filter_map(|file| {
            Some(PackEntry::Direct {
                url: file.downloads.into_iter().next()?,
                path: file.path,
                sha1: file.hashes.sha1,
                size: file.file_size,
            })
        })
        .collect();
    Some(PackManifest {
        name: index.name,
        version: index.version_id,
        game_version,
        loader,
        loader_version,
        side,
        files,
        overrides: vec!["overrides".to_owned(), format!("{side}-overrides")],
    })
}

fn curseforge(manifest: CurseForgeManifest, side: Side) -> Option<PackManifest> {
    let loader = manifest
        .minecraft
        .mod_loaders
        .iter()
        .find(|loader| loader.primary)
        .or_else(|| manifest.minecraft.mod_loaders.first());
    let (loader, loader_version) = match loader.and_then(|loader| loader.id.split_once('-')) {
        Some((name, version)) => (name.parse().ok()?, Some(version.to_owned())),
        None => (LoaderKind::Vanilla, None),
    };
    Some(PackManifest {
        name: manifest.name,
        version: manifest.version,
        game_version: manifest.minecraft.version,
        loader,
        loader_version,
        side,
        files: manifest
            .files
            .into_iter()
            .map(|file| {
                PackEntry::CurseForge(PackFileRef {
                    project_id: file.project_id,
                    file_id: file.file_id,
                })
            })
            .collect(),
        overrides: vec![manifest.overrides.unwrap_or_else(|| "overrides".to_owned())],
    })
}
