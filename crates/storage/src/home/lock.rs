use std::fs::{self, File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

use super::Layout;
use crate::StorageError;

#[derive(Debug)]
pub struct HomeLock {
    _file: File,
}

impl HomeLock {
    pub fn acquire(layout: &Layout) -> Result<Self, StorageError> {
        Self::lock(layout.root(), &layout.lock_file(), layout.root().to_owned())
    }

    pub fn acquire_daemon(layout: &Layout) -> Result<Self, StorageError> {
        Self::lock(layout.root(), &layout.daemon_lock_file(), layout.daemon())
    }

    fn lock(root: &Path, path: &Path, held: PathBuf) -> Result<Self, StorageError> {
        fs::create_dir_all(root).map_err(StorageError::io(root))?;
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path)
            .map_err(StorageError::io(path))?;

        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(StorageError::Locked(held)),
            Err(TryLockError::Error(error)) => Err(StorageError::io(path)(error)),
        }
    }
}
