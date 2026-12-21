use std::path::{Path, PathBuf};

use super::{BOOTSTRAP_FILE, BuildKind, Platform};

const APP_DIR: &str = "Hestia";
const DEBUG_HOME: &str = "data";
const DAEMON_DIR: &str = "daemon";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roots {
    anchor: PathBuf,
    default_home: PathBuf,
}

impl Roots {
    pub fn new(platform: &Platform) -> Self {
        match platform.build {
            BuildKind::Debug => Self {
                anchor: platform.exe_dir.clone(),
                default_home: platform.exe_dir.join(DEBUG_HOME),
            },
            BuildKind::Release => Self {
                anchor: platform.config_dir.join(APP_DIR),
                default_home: platform.data_dir.join(APP_DIR),
            },
        }
    }

    pub fn anchor(&self) -> &Path {
        &self.anchor
    }

    pub fn default_home(&self) -> &Path {
        &self.default_home
    }

    pub fn daemon(&self) -> PathBuf {
        self.anchor.join(DAEMON_DIR)
    }

    pub fn bootstrap(&self) -> PathBuf {
        self.anchor.join(BOOTSTRAP_FILE)
    }

    pub fn pointer(&self, home: &Path) -> Option<PathBuf> {
        (home != self.default_home).then(|| home.to_owned())
    }
}
