//! `frontend/src/api/types/`: ts-rs fills `generated/` while `proto`'s tests run, then the
//! module barrels and the channel table are written from `crates/proto`'s sources.

mod barrels;
mod channels;
mod render;
mod sources;

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::{Context, Result};

use crate::process;

const PROTO: &str = "crates/proto/src";
const OUT: &str = "frontend/src/api/types";

pub fn generate(root: &Path) -> Result<()> {
    let out = root.join(OUT);
    let generated = out.join("generated");

    println!("generating TypeScript bindings from proto…");
    match fs::remove_dir_all(&generated) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(error).with_context(|| format!("removing {}", generated.display()));
        }
        _ => {}
    }
    process::run(
        "cargo test -p proto --features ts",
        process::cargo()
            .args(["test", "-p", "proto", "--features", "ts"])
            .current_dir(root),
    )?;

    let sources = sources::load(&root.join(PROTO))?;
    barrels::generate(&sources, &out)?;
    channels::generate(&sources, &out)
}
