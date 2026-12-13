use std::collections::BTreeMap;

use common::download::Checksum;
use serde::Deserialize;

use super::resource::Resource;
use crate::java::install::{FileEntry, FileTree, InstallPlan, LinkEntry};

#[derive(Debug, Deserialize)]
pub(super) struct Manifest {
    files: BTreeMap<String, Entry>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Entry {
    File {
        #[serde(default)]
        executable: bool,
        downloads: Downloads,
    },
    Directory,
    Link {
        target: String,
    },
}

#[derive(Debug, Deserialize)]
struct Downloads {
    raw: Resource,
}

impl Manifest {
    pub(super) fn len(&self) -> usize {
        self.files.len()
    }

    pub(super) fn into_plan(self) -> InstallPlan {
        let mut tree = FileTree::default();
        for (path, entry) in self.files {
            match entry {
                Entry::Directory => tree.directories.push(path),
                Entry::File {
                    executable,
                    downloads,
                } => tree.files.push(FileEntry {
                    path,
                    url: downloads.raw.url,
                    size: downloads.raw.size,
                    checksum: Checksum::Sha1(downloads.raw.sha1),
                    executable,
                }),
                Entry::Link { target } => tree.links.push(LinkEntry { path, target }),
            }
        }
        InstallPlan::Files(tree)
    }
}
