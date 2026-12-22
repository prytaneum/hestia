use std::fs;
use std::io::ErrorKind;

use crate::fs::remove;
use crate::{Layout, StorageError};

pub fn cleanup(from: &Layout) -> Result<(), StorageError> {
    for entry in from
        .owned()
        .chain([from.lock_file(), from.daemon_lock_file()])
    {
        remove(&entry)?;
    }
    match fs::remove_dir(from.root()) {
        Ok(()) => Ok(()),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::NotFound | ErrorKind::DirectoryNotEmpty
            ) =>
        {
            Ok(())
        }
        Err(error) => Err(StorageError::io(from.root())(error)),
    }
}
