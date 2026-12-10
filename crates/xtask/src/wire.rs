//! The WIT wire table, the daemon's dispatch and the TypeScript API over them, written by the
//! `wire` tests of `host` and `packages/ui` when `HESTIA_GEN_WIRE` is set.

use std::path::Path;
use std::process::Command;

use anyhow::Result;

use crate::process;

const REGENERATE: &str = "HESTIA_GEN_WIRE";

pub fn generate(root: &Path) -> Result<()> {
    println!("generating the wire tables and the daemon dispatch from the WIT…");
    process::run(
        "cargo test --test wire",
        process::cargo()
            .args(["test", "--test", "wire"])
            .env(REGENERATE, "1")
            .current_dir(root),
    )?;

    println!("generating the TypeScript API from the tables…");
    process::run(
        "bun run test generate (packages/ui)",
        Command::new("bun")
            .args(["run", "test", "generate"])
            .env(REGENERATE, "1")
            .current_dir(root.join("packages/ui")),
    )?;

    println!("wrote crates/host/src/wire/ui.json, crates/host/src/api/dispatch.rs, packages/ui/src/api, and the fixture's table and client");
    Ok(())
}
