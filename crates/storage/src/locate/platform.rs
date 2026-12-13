use std::path::PathBuf;

use super::BuildKind;

#[derive(Debug, Clone)]
pub struct Platform {
    pub build: BuildKind,
    pub exe_dir: PathBuf,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
}
