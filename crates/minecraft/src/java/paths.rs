use std::path::PathBuf;

const PROBE_DIR: &str = "java-probe";

#[derive(Debug, Clone)]
pub struct JavaPaths {
    pub root: PathBuf,
    pub cache: PathBuf,
    pub staging: PathBuf,
}

impl JavaPaths {
    pub(crate) fn probe_dir(&self) -> PathBuf {
        self.staging.join(PROBE_DIR)
    }
}
