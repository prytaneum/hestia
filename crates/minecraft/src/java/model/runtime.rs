use std::path::PathBuf;

use serde::Serialize;

use super::{RuntimeId, Source};
use crate::host::Arch;

#[derive(Debug, Clone, Serialize)]
pub struct Runtime {
    pub id: RuntimeId,
    pub source: Source,
    pub major: u32,
    pub version: String,
    pub vendor: String,
    pub arch: Arch,
    pub executable: PathBuf,
}
