//! Where a file upstream metadata names lands on disk, and whether it is there.

use std::path::{Component, Path, PathBuf};

use anyhow::{bail, Result};

/// Join an upstream-supplied relative path under `root`, rejecting anything
/// absolute or traversing.
pub fn safe_join(root: &Path, relative: &str) -> Result<PathBuf> {
    let rel = Path::new(relative);
    if relative.is_empty()
        || rel.is_absolute()
        || rel.components().any(|c| !matches!(c, Component::Normal(_)))
    {
        bail!("unsafe artifact path: '{relative}'");
    }
    Ok(root.join(rel))
}

/// Whether the file is there at `size` bytes; a `size` of 0 accepts any length.
pub fn present(path: &Path, size: u64) -> bool {
    match std::fs::metadata(path) {
        Ok(m) => m.is_file() && (size == 0 || m.len() == size),
        Err(_) => false,
    }
}
