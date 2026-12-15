use std::collections::BTreeMap;

use serde::Deserialize;

use super::manifest::GAME_PLACEHOLDER;
use crate::game::{Arguments, Library, Processor, SidedData};
use crate::loader::VersionPatch;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(in crate::loader::modded) struct Profile {
    #[serde(default)]
    main_class: Option<String>,
    #[serde(default)]
    minecraft_arguments: Option<String>,
    #[serde(default)]
    arguments: Arguments,
    #[serde(default)]
    libraries: Vec<Library>,
    #[serde(default)]
    data: BTreeMap<String, SidedData>,
    #[serde(default)]
    processors: Vec<Processor>,
}

impl Profile {
    pub(in crate::loader::modded) fn into_patch(self, game: &str) -> VersionPatch {
        let libraries = self
            .libraries
            .into_iter()
            .map(|library| Library {
                name: library.name.replace(GAME_PLACEHOLDER, game),
                ..library
            })
            .collect();
        VersionPatch {
            main_class: self.main_class,
            minecraft_arguments: self.minecraft_arguments,
            arguments: self.arguments,
            libraries,
            data: self.data,
            processors: self.processors,
        }
    }
}
