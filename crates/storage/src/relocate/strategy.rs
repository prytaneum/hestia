use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::StorageError;

const RENAME_PROBE: &str = ".hestia-rename-probe";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Strategy {
    Rename,
    Copy,
}

impl Strategy {
    pub(super) fn detect(from: &Path, to: &Path) -> Result<Self, StorageError> {
        if same_filesystem(from, to)? {
            Ok(Self::Rename)
        } else {
            Ok(Self::Copy)
        }
    }
}

fn same_filesystem(from: &Path, to: &Path) -> Result<bool, StorageError> {
    let src = from.join(RENAME_PROBE);
    let dst = to.join(RENAME_PROBE);
    fs::write(&src, b"").map_err(StorageError::io(&src))?;

    let result = fs::rename(&src, &dst);
    let _ = fs::remove_file(&src);
    let _ = fs::remove_file(&dst);
    match result {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::CrossesDevices => Ok(false),
        Err(error) => Err(StorageError::io(to)(error)),
    }
}
