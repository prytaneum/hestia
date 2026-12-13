use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::Pending;
use crate::StorageError;
use crate::fs::{read_json, write_json};

pub const BOOTSTRAP_FILE: &str = "bootstrap.json";
const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bootstrap {
    pub version: u32,
    #[serde(default)]
    pub home: Option<PathBuf>,
    #[serde(default)]
    pub pending: Option<Pending>,
}

impl Default for Bootstrap {
    fn default() -> Self {
        Self {
            version: VERSION,
            home: None,
            pending: None,
        }
    }
}

impl Bootstrap {
    pub fn read(path: &Path) -> Result<Self, StorageError> {
        Ok(read_json(path)?.unwrap_or_default())
    }

    pub fn write(&self, path: &Path) -> Result<(), StorageError> {
        write_json(path, self)
    }
}
