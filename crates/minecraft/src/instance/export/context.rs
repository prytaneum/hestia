use std::path::{Path, PathBuf};
use ts_rs::TS;

use serde::{Deserialize, Serialize};

use crate::content::Content;
use crate::instance::{Instance, Modpack};

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub format: String,
    pub dest: PathBuf,
    pub include: Vec<String>,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Exported {
    pub path: PathBuf,
    pub links_failed: bool,
}

pub(crate) struct ExportContext<'a> {
    pub instance: &'a Instance,
    pub root: &'a Path,
    pub files: &'a [(PathBuf, u64)],
    pub pack: Option<&'a Modpack>,
    pub icon: Option<&'a [u8]>,
    pub request: &'a ExportRequest,
    pub content: &'a Content,
}
