use std::fs::File;
use std::io::{self, BufReader};
use std::path::{Path, PathBuf};

use crate::core::fs;
use crate::game::{GameError, GamePaths};

pub(in crate::install) struct NativeJar {
    pub path: PathBuf,
    pub exclude: Vec<String>,
}

pub(in crate::install) async fn extract(
    paths: &GamePaths,
    id: &str,
    jars: Vec<NativeJar>,
) -> Result<(), GameError> {
    let staged = paths.staging_dir("natives", id);
    let target = paths.natives_dir(id);

    let unpack_into = staged.clone();
    let result = tokio::task::spawn_blocking(move || unpack_all(&jars, &unpack_into))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()));
    if let Err(error) = result {
        fs::discard(&staged).await;
        return Err(error);
    }

    let trash = paths.staging_dir("natives-replaced", id);
    if let Err(error) = fs::commit(&staged, &target, &trash).await {
        fs::discard(&staged).await;
        return Err(GameError::io(&target)(error));
    }
    Ok(())
}

fn unpack_all(jars: &[NativeJar], into: &Path) -> Result<(), GameError> {
    std::fs::create_dir_all(into).map_err(GameError::io(into))?;
    for jar in jars {
        unpack(jar, into).map_err(GameError::io(&jar.path))?;
    }
    Ok(())
}

fn unpack(jar: &NativeJar, into: &Path) -> io::Result<()> {
    let mut archive = zip::ZipArchive::new(BufReader::new(File::open(&jar.path)?))?;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index)?;
        if entry.is_dir() || entry.is_symlink() {
            continue;
        }
        let name = entry
            .name()
            .map(std::borrow::Cow::into_owned)
            .unwrap_or_default();
        if jar
            .exclude
            .iter()
            .any(|prefix| name.starts_with(prefix.as_str()))
        {
            continue;
        }
        let Some(relative) = entry.enclosed_name() else {
            tracing::warn!(%name, "skipping unsafe native entry");
            continue;
        };
        let dest = into.join(relative);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = File::create(&dest)?;
        io::copy(&mut entry, &mut file)?;
    }
    Ok(())
}
