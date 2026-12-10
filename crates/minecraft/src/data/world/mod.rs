//! Save worlds, one reader per edition. Both are best-effort: a damaged world
//! still lists as its folder.

use std::path::Path;

pub mod bedrock;
pub mod java;

/// A world's own thumbnail, base64-encoded; empty when it has none.
fn read_icon(path: &Path) -> String {
    use base64::Engine;
    match std::fs::read(path) {
        Ok(bytes) => base64::engine::general_purpose::STANDARD.encode(bytes),
        Err(_) => String::new(),
    }
}
