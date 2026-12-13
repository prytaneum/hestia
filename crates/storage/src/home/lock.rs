use std::fs::{self, File, OpenOptions, TryLockError};

use super::Layout;
use crate::StorageError;

#[derive(Debug)]
pub struct HomeLock {
    _file: File,
}

impl HomeLock {
    pub fn acquire(layout: &Layout) -> Result<Self, StorageError> {
        fs::create_dir_all(layout.root()).map_err(StorageError::io(layout.root()))?;
        let path = layout.lock_file();
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(StorageError::io(&path))?;

        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(StorageError::Locked(layout.root().to_owned())),
            Err(TryLockError::Error(error)) => Err(StorageError::io(&path)(error)),
        }
    }
}
