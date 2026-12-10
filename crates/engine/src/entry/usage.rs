use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use proto::content::ContentKind;
use proto::disk::DiskBreakdown;

use crate::content::install::kind_dir;
use crate::servers::backup;

#[derive(Default)]
pub struct Usage {
    pub total_bytes: u64,
    pub breakdown: DiskBreakdown,
}

struct Layout<'a> {
    entry_dir: &'a Path,
    data_dir: &'a Path,
    worlds_dir: &'a Path,
    backups_dir: PathBuf,
    content_dirs: Vec<&'static str>,
}

/// Sums regular files under `dir`, treating a symlink/junction as a boundary
/// (a linked sync folder points into the shared store, not this entry).
pub fn dir_size(dir: &Path) -> u64 {
    let mut total = 0;
    walk(dir, &mut |_, bytes| total += bytes);
    total
}

/// An entry's footprint, in which a game directory file hardlinked to its
/// managed copy is counted once.
pub fn measure(entry_dir: &Path, data_dir: &Path, worlds_dir: &Path) -> Usage {
    let layout = Layout {
        entry_dir,
        data_dir,
        worlds_dir,
        backups_dir: backup::backups_dir(entry_dir),
        content_dirs: [
            ContentKind::Mod,
            ContentKind::Plugin,
            ContentKind::ResourcePack,
            ContentKind::Shader,
            ContentKind::DataPack,
            ContentKind::BehaviorPack,
        ]
        .into_iter()
        .filter_map(|kind| kind_dir(kind).ok())
        .chain(["resource_packs"])
        .collect(),
    };
    let mut usage = Usage::default();
    walk(entry_dir, &mut |path, bytes| {
        layout.add(path, bytes, &mut usage)
    });
    usage
}

fn walk(dir: &Path, visit: &mut dyn FnMut(&Path, u64)) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            walk(&path, visit);
        } else if let Ok(meta) = entry.metadata() {
            visit(&path, meta.len());
        }
    }
}

impl Layout<'_> {
    fn add(&self, path: &Path, bytes: u64, usage: &mut Usage) {
        if self.is_mirror(path) {
            return;
        }
        usage.total_bytes += bytes;
        let part = if path.starts_with(&self.backups_dir) {
            &mut usage.breakdown.backups_bytes
        } else if self.is_content(path) {
            &mut usage.breakdown.content_bytes
        } else if path.starts_with(self.worlds_dir) {
            &mut usage.breakdown.worlds_bytes
        } else {
            return;
        };
        *part += bytes;
    }

    fn is_mirror(&self, path: &Path) -> bool {
        let (Some(folder), Some(name)) =
            (path.parent().and_then(Path::file_name), path.file_name())
        else {
            return false;
        };
        path.starts_with(self.data_dir)
            && self.is_content_dir(folder)
            && same_file::is_same_file(path, self.entry_dir.join(folder).join(name))
                .unwrap_or(false)
    }

    /// A kind's managed or load directory, or a world's own `datapacks`. Packs
    /// carried inside a Bedrock world belong to that world.
    fn is_content(&self, path: &Path) -> bool {
        let root = if path.starts_with(self.data_dir) {
            self.data_dir
        } else {
            self.entry_dir
        };
        let Ok(relative) = path.strip_prefix(root) else {
            return false;
        };
        let mut folders = relative.parent().into_iter().flat_map(Path::iter);
        if path.starts_with(self.worlds_dir) {
            folders.any(|folder| folder == "datapacks")
        } else {
            folders
                .next()
                .is_some_and(|folder| self.is_content_dir(folder))
        }
    }

    fn is_content_dir(&self, folder: &OsStr) -> bool {
        self.content_dirs.iter().any(|dir| folder == *dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, bytes: usize) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0u8; bytes]).unwrap();
    }

    #[test]
    fn an_entry_is_split_by_what_it_holds_and_mirrors_count_once() {
        let dir = tempfile::tempdir().unwrap();
        let entry = dir.path();
        let data = entry.join("data");
        let saves = data.join("saves");
        write(&saves.join("w/level.dat"), 1);
        write(&entry.join("mods/a.jar"), 20);
        write(&entry.join("datapacks/d.zip"), 300);
        write(&entry.join("backups/b.tar.gz"), 4_000);
        write(&data.join("options.txt"), 50_000);
        fs::create_dir_all(data.join("mods")).unwrap();
        fs::hard_link(entry.join("mods/a.jar"), data.join("mods/a.jar")).unwrap();
        fs::create_dir_all(saves.join("w/datapacks")).unwrap();
        fs::hard_link(
            entry.join("datapacks/d.zip"),
            saves.join("w/datapacks/d.zip"),
        )
        .unwrap();

        let usage = measure(entry, &data, &saves);

        assert_eq!(usage.total_bytes, 54_321);
        assert_eq!(
            usage.breakdown,
            DiskBreakdown {
                worlds_bytes: 1,
                content_bytes: 320,
                backups_bytes: 4_000,
            }
        );
    }
}
