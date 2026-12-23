use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::importer::bare;
use crate::core::fs;
use crate::instance::import::{Candidate, ImportFiles};
use crate::loader::{GameVersion, LoaderKind, Loaders, VersionKind};

const NAME: &str = "Minecraft";
const PROFILES: [&str; 2] = [
    "launcher_profiles.json",
    "launcher_profiles_microsoft_store.json",
];
const VERSIONS: &str = "versions";
const DOWNLOADS: [&str; 6] = [
    "assets",
    "bin",
    "libraries",
    "runtime",
    VERSIONS,
    "webcache2",
];
const PRIVATE_PREFIX: &str = "launcher_";
const LATEST_RELEASE: &str = "latest-release";
const LATEST_SNAPSHOT: &str = "latest-snapshot";

#[derive(Deserialize)]
struct Launcher {
    profiles: HashMap<String, Profile>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    last_version_id: Option<String>,
    last_used: Option<DateTime<Utc>>,
    game_dir: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Version {
    inherits_from: Option<String>,
}

pub(super) async fn read(dir: &Path, loaders: &Loaders) -> Option<Candidate> {
    let mut found = false;
    let mut profiles = Vec::new();
    for file in PROFILES {
        if let Some(launcher) = fs::read_json::<Launcher>(&dir.join(file)).await {
            found = true;
            profiles.extend(launcher.profiles.into_values());
        }
    }
    if !found {
        return None;
    }
    let last = profiles
        .into_iter()
        .filter(|profile| profile.game_dir.as_deref().is_none_or(|own| own == dir))
        .max_by_key(|profile| profile.last_used)
        .and_then(|profile| profile.last_version_id);
    let base = Candidate {
        name: NAME.to_owned(),
        files: ImportFiles::Folder {
            path: dir.to_path_buf(),
            except: launcher_files(dir).await,
        },
        ..bare(dir)
    };
    let known = loaders
        .game_versions(LoaderKind::Vanilla)
        .await
        .unwrap_or_default();
    let Some((game, parent)) = game_of(dir, last, &known).await else {
        return Some(base);
    };
    let (loader, loader_version) = match parent {
        None => (Some(LoaderKind::Vanilla), None),
        Some(id) => loaders.installed(&id, &game).unzip(),
    };
    Some(Candidate {
        game_version: Some(game),
        loader,
        loader_name: loader.map(|loader| loader.to_string()),
        loader_version,
        ..base
    })
}

async fn game_of(
    dir: &Path,
    last: Option<String>,
    known: &[GameVersion],
) -> Option<(String, Option<String>)> {
    let id = last?;
    let latest = match id.as_str() {
        LATEST_RELEASE => known
            .iter()
            .find(|version| version.kind == VersionKind::Release),
        LATEST_SNAPSHOT => known.first(),
        _ => known.iter().find(|version| version.id == id),
    };
    if let Some(version) = latest {
        return Some((version.id.clone(), None));
    }
    if !fs::is_single(&id) {
        return None;
    }
    let file = dir.join(VERSIONS).join(&id).join(format!("{id}.json"));
    let parent = fs::read_json::<Version>(&file).await?.inherits_from?;
    known
        .iter()
        .any(|version| version.id == parent)
        .then_some((parent, Some(id)))
}

async fn launcher_files(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = DOWNLOADS.iter().map(PathBuf::from).collect();
    if let Ok(mut entries) = tokio::fs::read_dir(dir).await {
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with(PRIVATE_PREFIX) {
                found.push(name.into());
            }
        }
    }
    found
}
