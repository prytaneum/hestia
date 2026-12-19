use std::collections::HashSet;

use serde::Deserialize;

pub(super) const GAME_PLACEHOLDER: &str = "${modrinth.gameVersion}";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::loader::modded) struct Manifest {
    game_versions: Vec<GameEntry>,
    #[serde(default)]
    version_groups: Vec<VersionGroup>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GameEntry {
    id: String,
    #[serde(default)]
    version_group: Option<String>,
    #[serde(default)]
    loaders: Vec<LoaderEntry>,
}

#[derive(Debug, Clone, Deserialize)]
struct VersionGroup {
    id: String,
    loaders: Vec<LoaderEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub(in crate::loader::modded) struct LoaderEntry {
    pub id: String,
    pub url: String,
    #[serde(default)]
    pub stable: bool,
}

impl Manifest {
    pub(in crate::loader::modded) fn games(&self) -> HashSet<String> {
        self.game_versions
            .iter()
            .filter(|entry| entry.id != GAME_PLACEHOLDER)
            .map(|entry| entry.id.clone())
            .collect()
    }

    pub(in crate::loader::modded) fn loaders(&self, game: &str) -> &[LoaderEntry] {
        let Some(entry) = self.game_versions.iter().find(|entry| entry.id == game) else {
            return &[];
        };
        if let Some(group) = &entry.version_group {
            return self
                .version_groups
                .iter()
                .find(|candidate| candidate.id == *group)
                .map_or(&[], |group| group.loaders.as_slice());
        }
        if !entry.loaders.is_empty() {
            return &entry.loaders;
        }
        self.game_versions
            .iter()
            .find(|entry| entry.id == GAME_PLACEHOLDER)
            .map_or(&[], |shared| shared.loaders.as_slice())
    }

    pub(in crate::loader::modded) fn find(
        &self,
        game: &str,
        version: &str,
    ) -> Option<&LoaderEntry> {
        self.loaders(game).iter().find(|entry| entry.id == version)
    }
}
