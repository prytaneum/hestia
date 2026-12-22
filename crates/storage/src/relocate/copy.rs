use std::fs;
use std::io;
use std::path::Path;

use crate::StorageError;

pub(super) fn copy_tree(
    src: &Path,
    dst: &Path,
    advance: &mut impl FnMut(u64),
) -> Result<(), StorageError> {
    let metadata = fs::symlink_metadata(src).map_err(StorageError::io(src))?;
    if metadata.is_symlink() {
        return match copy_link(src, dst) {
            Ok(()) => Ok(()),
            Err(error) if cfg!(windows) && fs::metadata(src).is_ok() => {
                tracing::warn!(path = %src.display(), %error, "link not recreated, copying its contents");
                copy_followed(src, dst, advance)
            }
            Err(error) => Err(StorageError::io(dst)(error)),
        };
    }
    if metadata.is_file() {
        let bytes = fs::copy(src, dst).map_err(StorageError::io(dst))?;
        advance(bytes);
        return Ok(());
    }
    if !metadata.is_dir() {
        tracing::debug!(path = %src.display(), "skipping a special file");
        return Ok(());
    }

    fs::create_dir_all(dst).map_err(StorageError::io(dst))?;
    for entry in fs::read_dir(src).map_err(StorageError::io(src))? {
        let entry = entry.map_err(StorageError::io(src))?;
        copy_tree(&entry.path(), &dst.join(entry.file_name()), advance)?;
    }
    Ok(())
}

fn copy_followed(
    src: &Path,
    dst: &Path,
    advance: &mut impl FnMut(u64),
) -> Result<(), StorageError> {
    if fs::metadata(src).map_err(StorageError::io(src))?.is_file() {
        let bytes = fs::copy(src, dst).map_err(StorageError::io(dst))?;
        advance(bytes);
        return Ok(());
    }
    fs::create_dir_all(dst).map_err(StorageError::io(dst))?;
    for entry in fs::read_dir(src).map_err(StorageError::io(src))? {
        let entry = entry.map_err(StorageError::io(src))?;
        copy_tree(&entry.path(), &dst.join(entry.file_name()), advance)?;
    }
    Ok(())
}

#[cfg(unix)]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(src)?, dst)
}

#[cfg(windows)]
fn copy_link(src: &Path, dst: &Path) -> io::Result<()> {
    let target = fs::read_link(src)?;
    if fs::metadata(src).is_ok_and(|metadata| metadata.is_dir()) {
        std::os::windows::fs::symlink_dir(target, dst)
    } else {
        std::os::windows::fs::symlink_file(target, dst)
    }
}

#[cfg(not(any(unix, windows)))]
fn copy_link(_src: &Path, _dst: &Path) -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}
