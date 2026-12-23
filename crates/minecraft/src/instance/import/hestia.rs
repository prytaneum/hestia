use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use zip::ZipArchive;
use zip::result::ZipError;

use super::{Candidate, ImportFiles};
use crate::instance::export::{FILES, FORMAT, HestiaManifest, ICON, MANIFEST, ManifestIcon};
use crate::instance::icon::png_choice;
use crate::instance::{IconChoice, InstanceError};

pub(crate) async fn read_hestia(path: &Path) -> Result<Option<Candidate>, InstanceError> {
    let source = path.to_path_buf();
    let read = tokio::task::spawn_blocking(move || read(&source))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(InstanceError::io(path))?;
    let Some((manifest, png)) = read else {
        return Ok(None);
    };
    let folder = path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    if manifest.format > FORMAT {
        return Err(InstanceError::ImportUnsupported(folder));
    }
    let icon = match manifest.icon {
        Some(ManifestIcon::Generated { background, symbol }) => {
            Some(IconChoice::Generated { background, symbol })
        }
        Some(ManifestIcon::Image) => png.as_deref().and_then(png_choice),
        None => None,
    };
    Ok(Some(Candidate {
        folder,
        name: manifest.name,
        game_version: Some(manifest.game_version),
        loader: Some(manifest.loader),
        loader_name: Some(manifest.loader.to_string()),
        loader_version: manifest.loader_version,
        icon,
        memory_max: manifest.memory_max,
        jvm_args: manifest.jvm_args,
        resolution: manifest.resolution,
        pack: manifest.pack,
        files: ImportFiles::Archive {
            path: path.to_path_buf(),
            prefix: PathBuf::from(FILES),
        },
    }))
}

fn read(path: &Path) -> io::Result<Option<(HestiaManifest, Option<Vec<u8>>)>> {
    let Ok(mut zip) = ZipArchive::new(BufReader::new(File::open(path)?)) else {
        return Ok(None);
    };
    let Some(manifest) = entry(&mut zip, MANIFEST)? else {
        return Ok(None);
    };
    let manifest = serde_json::from_slice(&manifest).map_err(io::Error::other)?;
    Ok(Some((manifest, entry(&mut zip, ICON)?)))
}

fn entry(zip: &mut ZipArchive<BufReader<File>>, name: &str) -> io::Result<Option<Vec<u8>>> {
    let mut file = match zip.by_name(name) {
        Ok(file) => file,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
