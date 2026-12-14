use std::path::PathBuf;

use super::jobs::Jobs;
use crate::instance::InstanceError;
use crate::instance::meta::Library;
use crate::instance::rules::{Environment, allows, arch_bits, os_name};

pub(super) struct NativeJar {
    pub path: PathBuf,
    pub exclude: Vec<String>,
}

pub(super) fn jobs(
    libraries: &[Library],
    root: &std::path::Path,
    environment: &Environment,
    jobs: &mut Jobs,
) -> Result<Vec<NativeJar>, InstanceError> {
    let mut natives = Vec::new();
    for library in applicable(libraries, environment) {
        if !library.downloadable {
            continue;
        }
        if let Some(classifier) =
            library.natives_classifier(os_name(environment.os), arch_bits(environment.arch))
        {
            match library.classifier(&classifier) {
                Some(artifact) => natives.push(NativeJar {
                    path: jobs.artifact(root, &artifact)?,
                    exclude: library
                        .extract
                        .as_ref()
                        .map(|extract| extract.exclude.clone())
                        .unwrap_or_default(),
                }),
                None => {
                    tracing::warn!(library = %library.name, %classifier, "native classifier missing");
                }
            }
        }
        if let Some(artifact) = library.artifact() {
            jobs.artifact(root, &artifact)?;
        }
    }
    Ok(natives)
}

pub(crate) fn applicable<'a>(
    libraries: &'a [Library],
    environment: &'a Environment,
) -> impl Iterator<Item = &'a Library> {
    libraries
        .iter()
        .filter(|library| allows(library.rules.as_deref(), environment))
}
