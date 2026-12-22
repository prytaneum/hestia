use std::collections::HashSet;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

const HIDDEN_DIRS: [&str; 5] = ["logs", "crash-reports", ".fabric", ".mixin.out", ".cache"];
const HIDDEN_FILES: [&str; 1] = ["session.lock"];
const PRIVATE_PREFIX: &str = ".hestia-";

pub(crate) struct Walked {
    pub(crate) files: Vec<(PathBuf, u64)>,
    pub(crate) total: u64,
}

pub(crate) fn walk(root: &Path) -> io::Result<Walked> {
    let mut files = Vec::new();
    let mut visited = HashSet::new();
    let mut pending = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let dir = root.join(&relative);
        if !visited.insert(common::fs::canonical(&dir)?) {
            continue;
        }
        let top = relative.as_os_str().is_empty();
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let name = entry.file_name();
            if top && name.to_string_lossy().starts_with(PRIVATE_PREFIX) {
                continue;
            }
            let path = relative.join(&name);
            let Ok(metadata) = std::fs::metadata(entry.path()) else {
                continue;
            };
            if metadata.is_dir() {
                if !(top && listed(&name, &HIDDEN_DIRS)) {
                    pending.push(path);
                }
            } else if !listed(&name, &HIDDEN_FILES) {
                files.push((path, metadata.len()));
            }
        }
    }
    let total = files.iter().map(|(_, size)| size).sum();
    Ok(Walked { files, total })
}

fn listed(name: &OsStr, list: &[&str]) -> bool {
    list.iter().any(|entry| name == *entry)
}
