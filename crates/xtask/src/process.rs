use std::process::{Command, Stdio};

use anyhow::{ensure, Context, Result};

/// The cargo running this xtask.
pub fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Runs a generator step to completion, keeping only its stderr.
pub fn run(step: &str, command: &mut Command) -> Result<()> {
    let status = command
        .stdout(Stdio::null())
        .status()
        .with_context(|| format!("{step}: failed to start"))?;
    ensure!(status.success(), "{step} failed: {status}");
    Ok(())
}
