use std::fs::File;
use std::io::{self, BufReader, Read, Seek};
use std::path::{Path, PathBuf};

use zip::ZipArchive;

use super::instance;
use crate::instance::InstanceError;
use crate::instance::icon::png_choice;
use crate::instance::import::{Candidate, ImportFiles};

const MARKER: &str = "instance.cfg";
const PACK_MARKERS: [&str; 2] = ["modrinth.index.json", "manifest.json"];
const GAME_DIRS: [&str; 2] = ["minecraft", ".minecraft"];

pub(crate) async fn read_archive(path: &Path) -> Result<Option<Candidate>, InstanceError> {
    let source = path.to_path_buf();
    tokio::task::spawn_blocking(move || read(&source))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
        .map_err(InstanceError::io(path))
}

fn read(path: &Path) -> io::Result<Option<Candidate>> {
    let Ok(mut zip) = ZipArchive::new(BufReader::new(File::open(path)?)) else {
        return Ok(None);
    };
    let names: Vec<PathBuf> = zip
        .file_names()
        .flatten()
        .map(|name| PathBuf::from(name.as_ref()))
        .collect();
    if PACK_MARKERS
        .iter()
        .any(|marker| names.iter().any(|name| name == Path::new(marker)))
    {
        return Ok(None);
    }
    let Some(prefix) = names
        .iter()
        .filter(|name| name.file_name().is_some_and(|file| file == MARKER))
        .filter_map(|name| name.parent())
        .filter(|parent| parent.components().count() <= 1)
        .min_by_key(|parent| parent.components().count())
        .map(Path::to_path_buf)
    else {
        return Ok(None);
    };
    let Some(game) = GAME_DIRS.iter().map(|dir| prefix.join(dir)).find(|dir| {
        names
            .iter()
            .any(|name| name.starts_with(dir) && name != dir)
    }) else {
        return Ok(None);
    };
    let (Some(cfg), Some(pack)) = (
        entry(&mut zip, &prefix.join(MARKER))?,
        entry(&mut zip, &prefix.join("mmc-pack.json"))?,
    ) else {
        return Ok(None);
    };
    let folder = path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let files = ImportFiles::Archive {
        path: path.to_path_buf(),
        prefix: game,
    };
    let Some(parsed) = instance::parse(folder, &String::from_utf8_lossy(&cfg), &pack, files) else {
        return Ok(None);
    };
    let mut candidate = parsed.candidate;
    if let Some(key) = parsed.icon_key {
        candidate.icon = entry(&mut zip, &prefix.join(format!("{key}.png")))?
            .as_deref()
            .and_then(png_choice);
    }
    Ok(Some(candidate))
}

fn entry<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &Path) -> io::Result<Option<Vec<u8>>> {
    let name = name.to_string_lossy().replace('\\', "/");
    let mut file = match zip.by_name(&name) {
        Ok(file) => file,
        Err(zip::result::ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
