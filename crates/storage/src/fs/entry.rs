use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::StorageError;

pub(crate) fn exists(path: &Path) -> Result<bool, StorageError> {
    path.try_exists().map_err(StorageError::io(path))
}

pub(crate) fn remove(path: &Path) -> Result<(), StorageError> {
    let result = match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) => Err(error),
    };
    match result {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(StorageError::io(path)(error)),
    }
}
