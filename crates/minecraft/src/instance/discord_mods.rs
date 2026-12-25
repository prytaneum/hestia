use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

use uuid::Uuid;
use zip::ZipArchive;

use super::{InstanceError, Instances};

const PACKAGES: [&str; 9] = [
    "com/gitlab/cdagaming/craftpresence/",
    "com/sunekaer/sdrp/",
    "com/sunekaer/mods/sdrp/",
    "com/hypherionmc/simplerpc/",
    "me/hypherionmc/simplerpc/",
    "com/phasesdiscord/",
    "com/tinsl/discordrpc/",
    "com/niksne/vanillarpc/",
    "ru/niksne/vanillarpc/",
];

impl Instances {
    pub async fn has_discord_mod(&self, id: Uuid) -> Result<bool, InstanceError> {
        let dir = self.dir(id).join("mods");
        tokio::task::spawn_blocking(move || any(&dir).map_err(InstanceError::io(&dir)))
            .await
            .map_err(|error| InstanceError::Internal(error.to_string()))?
    }
}

fn any(dir: &Path) -> io::Result<bool> {
    let entries = match dir.read_dir() {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let path = entry?.path();
        let is_jar = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("jar"));
        if is_jar && shows_presence(&path) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn shows_presence(path: &Path) -> bool {
    File::open(path)
        .ok()
        .and_then(|file| ZipArchive::new(BufReader::new(file)).ok())
        .is_some_and(|jar| {
            jar.file_names()
                .flatten()
                .any(|name| PACKAGES.iter().any(|package| name.starts_with(package)))
        })
}
