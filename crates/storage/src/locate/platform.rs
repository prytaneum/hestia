use std::path::{Path, PathBuf};

use super::BuildKind;
use crate::StorageError;

#[derive(Debug, Clone)]
pub struct Platform {
    pub build: BuildKind,
    pub exe_dir: PathBuf,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
}

impl Platform {
    pub fn current() -> Result<Self, StorageError> {
        let exe = std::env::current_exe().map_err(StorageError::io(Path::new("current_exe")))?;
        let var = |name| {
            std::env::var_os(name)
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        };
        let home = || var("HOME");
        let (config_dir, data_dir) = if cfg!(windows) {
            let app_data = var("APPDATA").ok_or(StorageError::NoUserDir)?;
            (app_data.clone(), app_data)
        } else {
            let config = var("XDG_CONFIG_HOME").or_else(|| home().map(|home| home.join(".config")));
            let data = var("XDG_DATA_HOME")
                .or_else(|| home().map(|home| home.join(".local").join("share")));
            (
                config.ok_or(StorageError::NoUserDir)?,
                data.ok_or(StorageError::NoUserDir)?,
            )
        };
        Ok(Self {
            build: BuildKind::current(),
            exe_dir: exe.parent().map_or_else(PathBuf::new, Path::to_owned),
            config_dir,
            data_dir,
        })
    }
}
