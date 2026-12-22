use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::{Layout, StorageError};

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Stats {
    pub(super) files: u64,
    pub(super) bytes: u64,
}

pub fn size(layout: &Layout) -> Result<u64, StorageError> {
    let mut bytes = 0;
    for entry in layout.owned() {
        bytes += stats(&entry)?.bytes;
    }
    Ok(bytes)
}

pub(super) fn stats(path: &Path) -> Result<Stats, StorageError> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Stats::default()),
        Err(error) => return Err(StorageError::io(path)(error)),
    };
    if metadata.is_symlink() {
        return Ok(Stats { files: 1, bytes: 0 });
    }
    if metadata.is_file() {
        return Ok(Stats {
            files: 1,
            bytes: metadata.len(),
        });
    }
    if !metadata.is_dir() {
        return Ok(Stats::default());
    }

    let mut total = Stats::default();
    for entry in fs::read_dir(path).map_err(StorageError::io(path))? {
        let entry = entry.map_err(StorageError::io(path))?;
        let child = stats(&entry.path())?;
        total.files += child.files;
        total.bytes += child.bytes;
    }
    Ok(total)
}
