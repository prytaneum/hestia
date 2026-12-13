use std::path::PathBuf;

use serde::Serialize;
use storage::relocate::RelocateMode;

#[derive(Debug, Clone, Serialize)]
pub struct Scheduled {
    pub to: PathBuf,
    pub mode: RelocateMode,
}
