use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::StorageError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub total: u64,
    pub available: u64,
}

pub fn space(path: &Path) -> Result<Space, StorageError> {
    let stats = fs4::statvfs(path).map_err(StorageError::io(path))?;
    Ok(Space {
        total: stats.total_space(),
        available: stats.available_space(),
    })
}

pub fn size(dir: &Path) -> u64 {
    let mut bytes = 0;
    let mut pending = vec![dir.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) => {
                if error.kind() != ErrorKind::NotFound {
                    tracing::debug!(path = %dir.display(), %error, "directory left out of the size");
                }
                continue;
            }
        };
        for entry in entries.flatten() {
            let path = entry.path();
            match fs::symlink_metadata(&path) {
                Ok(metadata) if metadata.is_dir() => pending.push(path),
                Ok(metadata) if metadata.is_file() => bytes += metadata.len(),
                _ => {}
            }
        }
    }
    bytes
}
