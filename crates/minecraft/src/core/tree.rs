use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};

use common::fs::Walked;

use super::archive::{is_gone, is_held, open, unreadable};
use super::fs::unzip;

const HIDDEN_DIRS: [&str; 5] = ["logs", "crash-reports", ".fabric", ".mixin.out", ".cache"];
const HIDDEN_FILES: [&str; 1] = ["session.lock"];
const PRIVATE_PREFIX: &str = ".hestia-";

pub(crate) fn walk(root: &Path) -> io::Result<Walked> {
    walk_except(root, &[])
}

pub(crate) fn walk_except(root: &Path, except: &[PathBuf]) -> io::Result<Walked> {
    common::fs::walk(root, |path, is_dir| {
        is_shown(path, is_dir) && !except.iter().any(|excepted| excepted == path)
    })
}

pub(crate) fn is_shown(path: &Path, is_dir: bool) -> bool {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let top = path.components().count() == 1;
    if top && name.starts_with(PRIVATE_PREFIX) {
        return false;
    }
    if is_dir {
        !top || !HIDDEN_DIRS.contains(&name.as_ref())
    } else {
        !HIDDEN_FILES.contains(&name.as_ref())
    }
}

pub(crate) fn copy(
    source: &Path,
    walked: &Walked,
    target: &Path,
    live: bool,
    mut on_bytes: impl FnMut(u64) -> io::Result<()>,
) -> io::Result<Vec<PathBuf>> {
    std::fs::create_dir_all(target)?;
    let mut held = Vec::new();
    for (relative, _) in &walked.files {
        match copy_file(&source.join(relative), &target.join(relative)) {
            Ok(bytes) => on_bytes(bytes)?,
            Err(error) if live && is_gone(&error) => {}
            Err(error) if live && is_held(&error) => held.push(relative),
            Err(error) => return Err(unreadable(&source.join(relative), &error)),
        }
    }
    let mut skipped = Vec::new();
    for relative in held {
        let into = target.join(relative);
        match copy_file(&source.join(relative), &into) {
            Ok(bytes) => on_bytes(bytes)?,
            Err(error) => {
                tracing::warn!(path = %relative.display(), %error, "left out of the copy");
                let _ = std::fs::remove_file(&into);
                if !is_gone(&error) {
                    skipped.push(relative.clone());
                }
            }
        }
    }
    Ok(skipped)
}

fn copy_file(from: &Path, to: &Path) -> io::Result<u64> {
    let modified = std::fs::metadata(from)?.modified();
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let bytes = std::fs::copy(from, to)?;
    if let (Ok(modified), Ok(copy)) = (modified, File::options().write(true).open(to)) {
        let _ = copy.set_modified(modified);
    }
    Ok(bytes)
}

pub(crate) fn packed_size(archive: &Path, prefix: &Path) -> io::Result<u64> {
    let mut zip = open(archive)?;
    let mut total = 0;
    for index in 0..zip.len() {
        let entry = zip.by_index_raw(index)?;
        if entry
            .enclosed_name()
            .is_some_and(|name| name.starts_with(prefix))
        {
            total += entry.size();
        }
    }
    Ok(total)
}

pub(crate) fn unpack(
    archive: &Path,
    prefix: &Path,
    target: &Path,
    on_bytes: impl FnMut(u64) -> io::Result<()>,
) -> io::Result<()> {
    std::fs::create_dir_all(target)?;
    unzip(&mut open(archive)?, prefix, target, |path| path, on_bytes)
}
