use std::path::PathBuf;
use ts_rs::TS;

use serde::Serialize;
use storage::relocate::RelocateMode;

#[derive(Debug, Clone, Serialize, TS)]
pub struct Scheduled {
    pub to: PathBuf,
    pub mode: RelocateMode,
}
