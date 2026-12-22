use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use super::RelocateMode;
use crate::locate::require_absolute;
use crate::{BOOTSTRAP_FILE, Layout, StorageError};

const PROBE: &str = ".hestia-probe";

pub fn validate_target(
    current: &Path,
    target: &Path,
    mode: RelocateMode,
) -> Result<(), StorageError> {
    require_absolute(target)?;

    let current_real = resolve_existing(current);
    let target_real = resolve_existing(target);
    if current_real == target_real {
        return Err(StorageError::SameAsCurrent(target.to_owned()));
    }
    if target_real.starts_with(&current_real) || current_real.starts_with(&target_real) {
        return Err(StorageError::Overlaps(target.to_owned()));
    }

    match fs::metadata(target) {
        Ok(metadata) if !metadata.is_dir() => {
            return Err(StorageError::NotADirectory(target.to_owned()));
        }
        Ok(_) => {
            let accepted =
                is_empty(target)? || (mode == RelocateMode::Switch && Layout::is_home(target));
            if !accepted {
                return Err(StorageError::NotEmpty(target.to_owned()));
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(StorageError::io(target)(error)),
    }

    probe_writable(target)
}

fn resolve_existing(path: &Path) -> PathBuf {
    let mut existing = path;
    let mut rest = Vec::new();
    loop {
        if let Ok(real) = common::fs::canonical(existing) {
            return rest.iter().rev().fold(real, |acc, part| acc.join(part));
        }
        match (existing.parent(), existing.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name.to_owned());
                existing = parent;
            }
            _ => return path.to_owned(),
        }
    }
}

fn is_empty(dir: &Path) -> Result<bool, StorageError> {
    let mut entries = fs::read_dir(dir).map_err(StorageError::io(dir))?;
    Ok(entries.all(|entry| entry.is_ok_and(|entry| entry.file_name() == BOOTSTRAP_FILE)))
}

fn probe_writable(target: &Path) -> Result<(), StorageError> {
    let not_writable = |source| StorageError::NotWritable {
        path: target.to_owned(),
        source,
    };
    fs::create_dir_all(target).map_err(not_writable)?;
    let probe = target.join(PROBE);
    fs::write(&probe, b"").map_err(not_writable)?;
    fs::remove_file(&probe).map_err(not_writable)
}
