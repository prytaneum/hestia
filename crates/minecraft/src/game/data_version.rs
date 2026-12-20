use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::Deserialize;
use zip::ZipArchive;

const VERSION_FILE: &str = "version.json";

#[derive(Deserialize)]
struct VersionFile {
    world_version: i32,
}

pub(crate) async fn data_version(client_jar: &Path) -> Option<i32> {
    let jar = client_jar.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let mut archive = ZipArchive::new(BufReader::new(File::open(jar).ok()?)).ok()?;
        let file: VersionFile =
            serde_json::from_reader(archive.by_name(VERSION_FILE).ok()?).ok()?;
        Some(file.world_version)
    })
    .await
    .ok()
    .flatten()
}
