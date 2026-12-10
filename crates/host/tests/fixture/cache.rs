use std::path::PathBuf;

use sha2::{Digest, Sha256};

use super::workspace::scratch;

pub fn cache_entry(plugin: &str) -> PathBuf {
    let name = hex::encode(Sha256::digest(plugin));
    scratch().join("plugin-cache").join(format!("{name}.cwasm"))
}
