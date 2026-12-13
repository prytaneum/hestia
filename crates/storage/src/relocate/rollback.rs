use std::fs;

use crate::fs::{exists, remove};
use crate::{Layout, StorageError};

pub fn rollback(from: &Layout, to: &Layout) -> Result<(), StorageError> {
    for (src, dst) in from.owned().zip(to.owned()) {
        if !exists(&dst)? {
            continue;
        }
        if exists(&src)? {
            remove(&dst)?;
        } else {
            fs::rename(&dst, &src).map_err(StorageError::io(&dst))?;
        }
    }
    Ok(())
}
