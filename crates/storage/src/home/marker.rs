use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::StorageError;
use crate::fs::{read_json, write_json};

pub const LAYOUT_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeMarker {
    pub layout: u32,
}

impl HomeMarker {
    pub fn current() -> Self {
        Self {
            layout: LAYOUT_VERSION,
        }
    }

    pub fn read(path: &Path) -> Result<Option<Self>, StorageError> {
        read_json(path)
    }

    pub fn write(self, path: &Path) -> Result<(), StorageError> {
        write_json(path, &self)
    }
}
