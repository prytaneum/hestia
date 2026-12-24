use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use zip::ZipArchive;
use zip::result::ZipError;

use crate::content::{Content, ContentError, PackManifest};
use crate::core::fs;
use crate::game::Side;

impl Content {
    pub async fn read_pack(
        &self,
        archive: &Path,
        side: Side,
    ) -> Result<PackManifest, ContentError> {
        for provider in self.providers.all() {
            let Some(index) = provider.pack_index() else {
                continue;
            };
            if let Some(found) = entry(archive, index.to_owned()).await? {
                return provider.read_pack(&found, side);
            }
        }
        Err(not_a_pack(archive))
    }
}

async fn entry(archive: &Path, name: String) -> Result<Option<Vec<u8>>, ContentError> {
    let path = archive.to_path_buf();
    let file = fs::blocking(move || File::open(path))
        .await
        .map_err(ContentError::io(archive))?;
    let found = fs::blocking(move || {
        let mut zip = ZipArchive::new(BufReader::new(file))?;
        let mut content = Vec::new();
        match zip.by_name(&name) {
            Ok(mut entry) => entry.read_to_end(&mut content)?,
            Err(ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(error),
        };
        Ok(Some(content))
    })
    .await;
    found.map_err(|_: ZipError| not_a_pack(archive))
}

fn not_a_pack(archive: &Path) -> ContentError {
    let name = archive.file_name().unwrap_or_default();
    ContentError::NotAPack(name.to_string_lossy().into_owned())
}
