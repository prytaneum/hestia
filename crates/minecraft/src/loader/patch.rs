use std::collections::{BTreeMap, HashSet};

use crate::game::{Arguments, Library, Processor, SidedData, VersionInfo};

#[derive(Debug, Clone)]
pub(super) struct VersionPatch {
    pub main_class: Option<String>,
    pub minecraft_arguments: Option<String>,
    pub arguments: Arguments,
    pub libraries: Vec<Library>,
    pub data: BTreeMap<String, SidedData>,
    pub processors: Vec<Processor>,
}

pub(super) fn merge(mut info: VersionInfo, patch: VersionPatch) -> VersionInfo {
    let replaced: HashSet<_> = patch
        .libraries
        .iter()
        .filter(|library| library.include_in_classpath)
        .filter_map(|library| {
            library.key().map(|(group, artifact, classifier)| {
                (
                    group.to_owned(),
                    artifact.to_owned(),
                    classifier.map(str::to_owned),
                )
            })
        })
        .collect();
    info.libraries.retain(|library| {
        library.key().is_none_or(|(group, artifact, classifier)| {
            !replaced.contains(&(
                group.to_owned(),
                artifact.to_owned(),
                classifier.map(str::to_owned),
            ))
        })
    });
    info.libraries.extend(patch.libraries);

    if !patch.arguments.game.is_empty() || !patch.arguments.jvm.is_empty() {
        let arguments = info.arguments.get_or_insert_with(Arguments::default);
        arguments.game.extend(patch.arguments.game);
        arguments.jvm.extend(patch.arguments.jvm);
    }
    if let Some(main_class) = patch.main_class {
        info.main_class = main_class;
    }
    if patch.minecraft_arguments.is_some() {
        info.minecraft_arguments = patch.minecraft_arguments;
    }
    info.data = patch.data;
    info.processors = patch.processors;
    info
}
