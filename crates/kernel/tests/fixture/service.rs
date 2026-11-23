use std::path::PathBuf;
use std::sync::OnceLock;

use super::workspace::build;

pub fn service_guest(name: &str) -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| build("guest-services"))
        .join(format!("{name}.wasm"))
}
