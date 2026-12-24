use std::collections::HashMap;
use std::path::PathBuf;

use async_trait::async_trait;
use serde::Serialize;

use super::archive::Archive;
use super::context::ExportContext;
use super::exporter::Exporter;
use crate::content::ProviderId;
use crate::instance::InstanceError;
use crate::loader::{LoaderKind, short_version};

const INDEX: &str = "modrinth.index.json";
const OVERRIDES: &str = "overrides";
const LINKABLE: [&str; 3] = ["mods", "resourcepacks", "shaderpacks"];

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Index<'a> {
    format_version: u32,
    game: &'static str,
    version_id: &'a str,
    name: &'a str,
    files: Vec<IndexFile>,
    dependencies: HashMap<&'static str, String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IndexFile {
    path: String,
    hashes: Hashes,
    downloads: Vec<String>,
    file_size: u64,
}

#[derive(Serialize)]
struct Hashes {
    sha1: String,
    sha512: String,
}

pub(super) struct Mrpack;

#[async_trait]
impl Exporter for Mrpack {
    fn id(&self) -> &str {
        "mrpack"
    }

    fn name(&self) -> &str {
        "Modrinth"
    }

    fn extension(&self) -> &str {
        "mrpack"
    }

    fn versioned(&self) -> bool {
        true
    }

    async fn plan(&self, context: &ExportContext<'_>) -> Result<Archive, InstanceError> {
        let linkable: Vec<PathBuf> = context
            .files
            .iter()
            .map(|(path, _)| path)
            .filter(|path| LINKABLE.iter().any(|dir| path.starts_with(dir)))
            .cloned()
            .collect();
        let mut archive = Archive::default();
        let mut links = if linkable.is_empty() {
            HashMap::new()
        } else {
            match context
                .content
                .download_links(context.root, &linkable, &ProviderId::MODRINTH)
                .await
            {
                Ok(links) => links,
                Err(error) => {
                    tracing::warn!(%error, "download links unavailable, embedding every file");
                    archive.links_failed = true;
                    HashMap::new()
                }
            }
        };
        let mut files = Vec::new();
        for (path, size) in context.files {
            let linked = links.remove(path).and_then(|file| {
                Some(IndexFile {
                    path: path.to_string_lossy().replace('\\', "/"),
                    hashes: Hashes {
                        sha1: file.sha1?,
                        sha512: file.sha512?,
                    },
                    downloads: vec![file.url?],
                    file_size: file.size,
                })
            });
            match linked {
                Some(file) => files.push(file),
                None => archive.file(context.root, path, *size, OVERRIDES),
            }
        }
        let instance = context.instance;
        let mut dependencies = HashMap::from([("minecraft", instance.game_version.clone())]);
        if let (Some(key), Some(version)) = (loader_key(instance.loader), &instance.loader_version)
        {
            dependencies.insert(
                key,
                short_version(&instance.game_version, version).to_owned(),
            );
        }
        let index = Index {
            format_version: 1,
            game: "minecraft",
            version_id: &context.request.version,
            name: &context.request.name,
            files,
            dependencies,
        };
        archive.entry(
            INDEX,
            serde_json::to_vec_pretty(&index)
                .map_err(|error| InstanceError::Internal(error.to_string()))?,
        );
        Ok(archive)
    }
}

fn loader_key(loader: LoaderKind) -> Option<&'static str> {
    match loader {
        LoaderKind::Vanilla => None,
        LoaderKind::Fabric => Some("fabric-loader"),
        LoaderKind::Quilt => Some("quilt-loader"),
        LoaderKind::Forge => Some("forge"),
        LoaderKind::NeoForge => Some("neoforge"),
    }
}
