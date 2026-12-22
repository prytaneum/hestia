use std::path::Path;

use common::download::{Downloader, Progress};

use super::{Jobs, NativeJar};
use crate::game::{Environment, GameError, Library, allows, arch_bits, os_name};

pub(in crate::install) fn jobs(
    libraries: &[Library],
    root: &Path,
    environment: &Environment,
    jobs: &mut Jobs,
) -> Result<Vec<NativeJar>, GameError> {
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

pub(crate) async fn fetch_libraries(
    libraries: &[Library],
    root: &Path,
    environment: &Environment,
    downloader: &Downloader,
    on_progress: impl FnMut(Progress),
) -> Result<(), GameError> {
    let mut planned = Jobs::default();
    jobs(libraries, root, environment, &mut planned)?;
    Ok(downloader.run(planned.into_vec(), on_progress).await?)
}

pub(crate) fn applicable<'a>(
    libraries: &'a [Library],
    environment: &'a Environment,
) -> impl Iterator<Item = &'a Library> {
    libraries
        .iter()
        .filter(|library| allows(library.rules.as_deref(), environment))
}
