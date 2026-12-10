//! The repository's code generators: `cargo xtask types` and `cargo xtask wire`.

mod process;
mod types;
mod wire;

use std::path::Path;

use anyhow::{bail, Context, Result};

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .context("xtask is not two directories below the repository root")?;
    match std::env::args().nth(1).as_deref() {
        Some("types") => types::generate(root),
        Some("wire") => wire::generate(root),
        _ => bail!("usage: cargo xtask <types|wire>"),
    }
}
