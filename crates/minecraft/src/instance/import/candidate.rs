use std::path::PathBuf;
use ts_rs::TS;

use serde::{Deserialize, Serialize};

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
    pub game_version: Option<String>,
    pub loader: Option<LoaderKind>,
    pub loader_name: Option<String>,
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
    Folder { path: PathBuf, except: Vec<PathBuf> },
    Archive { path: PathBuf, prefix: PathBuf },
}

impl ImportFiles {
    pub(crate) fn folder(path: PathBuf) -> Self {
        Self::Folder {
            path,
            except: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RunsOn {
    pub game_version: String,
    pub loader: LoaderKind,
}
