//! The last good copy of a catalogue response, so a read that only needs to
//! know what versions exist still answers when the network is gone.
//!
//! Keyed by URL, kept under `meta/` with the rest of the derived files — every
//! entry is re-downloadable, and reclaiming the directory costs nothing but the
//! next fetch. The root is process-global for the same reason the client is:
//! the catalogue readers are provider impls that hold no aggregate reference.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use sha2::{Digest, Sha256};

static ROOT: OnceLock<PathBuf> = OnceLock::new();

/// Point the store at the data home. Set once at engine construction; the first
/// caller wins, since a daemon's data home never moves.
pub fn set_root(dir: PathBuf) {
    let _ = ROOT.set(dir);
}

pub fn save(url: &str, body: &str) {
    let Some(dir) = ROOT.get() else {
        return;
    };
    if std::fs::create_dir_all(dir).is_ok() {
        let _ = common::fs::atomic::write(&entry_path(dir, url), body.as_bytes());
    }
}

pub fn load(url: &str) -> Option<String> {
    std::fs::read_to_string(entry_path(ROOT.get()?, url)).ok()
}

fn entry_path(dir: &Path, url: &str) -> PathBuf {
    let digest = hex::encode(Sha256::digest(url.as_bytes()));
    dir.join(format!("{digest}.json"))
}
