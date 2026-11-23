use std::path::PathBuf;
use std::sync::OnceLock;

use super::workspace::build;

pub fn guest(name: &str) -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| build("guest"))
        .join(format!("{name}.wasm"))
}
