use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

use crate::game::GameError;

const MANIFEST: &str = "META-INF/MANIFEST.MF";
const MAIN_CLASS: &str = "Main-Class:";

pub(super) async fn main_class(jar: &Path) -> Result<Option<String>, GameError> {
    let path: PathBuf = jar.to_path_buf();
    tokio::task::spawn_blocking(move || read(&path).map_err(GameError::io(&path)))
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
}

fn read(jar: &Path) -> io::Result<Option<String>> {
    let mut archive = zip::ZipArchive::new(BufReader::new(File::open(jar)?))?;
    let mut manifest = String::new();
    archive.by_name(MANIFEST)?.read_to_string(&mut manifest)?;
    Ok(manifest
        .lines()
        .find_map(|line| line.strip_prefix(MAIN_CLASS))
        .map(|class| class.trim().to_owned()))
}
