use std::path::PathBuf;
use ts_rs::TS;

use serde::Serialize;

const UNCHECKED: [&str; 3] = ["saves", "screenshots", "backups"];

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportEntry {
    pub path: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportTree {
    pub entries: Vec<ExportEntry>,
    pub unchecked: Vec<String>,
}

impl ExportTree {
    pub(crate) fn new(files: Vec<(PathBuf, u64)>) -> Self {
        let mut entries: Vec<ExportEntry> = files
            .into_iter()
            .map(|(path, size)| ExportEntry {
                path: path.to_string_lossy().replace('\\', "/"),
                size,
            })
            .collect();
        entries.sort_by(|a, b| a.path.cmp(&b.path));
        Self {
            entries,
            unchecked: UNCHECKED.iter().map(|path| (*path).to_owned()).collect(),
        }
    }
}
