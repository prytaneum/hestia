use std::path::PathBuf;
use ts_rs::TS;

use serde::Serialize;

use crate::content::InstallRequest;
use crate::instance::IconChoice;
use crate::launch::client::Resolution;
use crate::loader::LoaderKind;

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ImportCandidate")]
pub struct Candidate {
    pub folder: String,
    pub name: String,
    pub game_version: String,
    pub loader: Option<LoaderKind>,
    pub loader_name: String,
    pub loader_version: Option<String>,
    pub icon: Option<IconChoice>,
    pub memory_max: Option<u32>,
    pub jvm_args: Option<Vec<String>>,
    pub resolution: Option<Resolution>,
    pub pack: Option<InstallRequest>,
    #[serde(skip)]
    pub files: ImportFiles,
}

#[derive(Debug, Clone)]
pub enum ImportFiles {
    Folder(PathBuf),
    Archive { path: PathBuf, prefix: PathBuf },
}
