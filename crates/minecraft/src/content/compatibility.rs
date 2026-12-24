use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::files::scan;
use super::hash::HashedFile;
use super::identity::{recognized, updated};
use super::provider::{Target, Version, filters_loader};
use super::{Content, ContentError, ContentFile, Location, Source};

#[derive(Debug, Clone)]
pub enum Compatibility {
    Supported,
    Outdated { version: String },
    Unsupported,
    Unknown,
}

impl Content {
    pub async fn compatibility(
        &self,
        location: &Location,
        target: &Target,
    ) -> Result<Vec<(ContentFile, Compatibility)>, ContentError> {
        let mut local = Vec::new();
        for file in scan(&location.dir, location.kind).await? {
            let is_folder = file.hashed.is_none();
            if file.enabled && !(is_folder && is_empty(&location.dir.join(&file.file_name)).await) {
                local.push(file);
            }
        }
        let matches = self.identify(&local, Some(location.kind)).await;
        let sources = self.tracked(location.owner, &matches).await?;
        let games = target.game_versions();
        let accepted = filters_loader(location.kind, target);
        let mut known: HashMap<String, Compatibility> = HashMap::new();
        for provider in self.providers.all() {
            let installed: Vec<(HashedFile, Source)> = local
                .iter()
                .filter_map(|file| file.hashed.as_ref())
                .filter_map(|file| Some((file.clone(), sources.get(&file.key)?.clone())))
                .filter(|(_, source)| source.provider == provider.id())
                .collect();
            if installed.is_empty() || !provider.available().await {
                continue;
            }
            let files: Vec<HashedFile> = installed.iter().map(|(file, _)| file.clone()).collect();
            let supported: HashSet<String> = recognized(provider, &files)
                .await?
                .into_iter()
                .filter(|(_, version)| {
                    version
                        .game_versions
                        .iter()
                        .any(|game| games.contains(game))
                        && accepted.is_none_or(|accepted| {
                            version.loaders.is_empty()
                                || version.loaders.iter().any(|name| accepted.contains(name))
                        })
                })
                .map(|(key, _)| key)
                .collect();
            let (supported, rest): (Vec<_>, Vec<_>) = installed
                .into_iter()
                .partition(|(file, _)| supported.contains(&file.key));
            let updates: HashMap<String, Version> = updated(provider, &rest, location.kind, target)
                .await?
                .into_iter()
                .collect();
            known.extend(
                supported
                    .into_iter()
                    .map(|(file, _)| (file.key, Compatibility::Supported)),
            );
            known.extend(rest.into_iter().map(|(HashedFile { key, .. }, source)| {
                let compatibility = match updates.get(&key) {
                    Some(version) if version.id == source.version_id => Compatibility::Supported,
                    Some(version) if version.project_id == source.project_id => {
                        Compatibility::Outdated {
                            version: version.number.clone(),
                        }
                    }
                    _ => Compatibility::Unsupported,
                };
                (key, compatibility)
            }));
        }
        let mut checked: Vec<_> = local
            .into_iter()
            .map(|file| {
                let key = file.hashed.as_ref().map(|hashed| hashed.key.as_str());
                let compatibility = key
                    .and_then(|key| known.get(key))
                    .cloned()
                    .unwrap_or(Compatibility::Unknown);
                (ContentFile::new(file, &sources, &matches), compatibility)
            })
            .collect();
        checked.sort_by_cached_key(|(file, _)| file.name.to_lowercase());
        Ok(checked)
    }
}

async fn is_empty(pack: &Path) -> bool {
    let Ok(mut entries) = tokio::fs::read_dir(pack).await else {
        return false;
    };
    while let Ok(Some(entry)) = entries.next_entry().await {
        if entry.path().is_dir() {
            return false;
        }
    }
    true
}
