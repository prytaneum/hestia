//! The generators behind `scripts/gen-types.sh`. Both read `crates/proto` and write
//! `frontend/src/api/types/`, after ts-rs has filled its `generated/` directory.

mod barrels;
mod channels;
mod sources;
mod types;

use std::path::Path;

use anyhow::{bail, Context, Result};

const PROTO: &str = "crates/proto/src";
const OUT: &str = "frontend/src/api/types";

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .context("xtask is not two directories below the repository root")?;
    let command = std::env::args().nth(1);
    let generate = match command.as_deref() {
        Some("barrels") => barrels::generate,
        Some("channels") => channels::generate,
        _ => bail!("usage: cargo xtask <barrels|channels>"),
    };
    generate(&sources::load(&root.join(PROTO))?, &root.join(OUT))
}
