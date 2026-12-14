use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::fs;
use crate::instance::InstanceError;
use crate::instance::meta::Library;
use crate::instance::rules::{Environment, allows};

pub(crate) fn classpath(
    libraries: &[Library],
    root: &Path,
    environment: &Environment,
    client: PathBuf,
) -> Result<Vec<PathBuf>, InstanceError> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for library in libraries
        .iter()
        .filter(|library| library.include_in_classpath)
        .filter(|library| allows(library.rules.as_deref(), environment))
    {
        let Some(artifact) = library.artifact() else {
            continue;
        };
        let relative = artifact
            .path
            .as_deref()
            .ok_or_else(|| InstanceError::UnsafePath(library.name.clone()))?;
        let path = fs::contained(Path::new(relative))
            .map(|relative| root.join(relative))
            .ok_or_else(|| InstanceError::UnsafePath(relative.to_owned()))?;
        if seen.insert(path.clone()) {
            entries.push(path);
        }
    }
    entries.push(client);
    Ok(entries)
}
