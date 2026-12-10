use std::io::Write;
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};

/// The cargo running this xtask.
pub fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

/// Runs a generator step to completion. Its stdout is shown only when it fails, since a test
/// harness reports the failing assertion there.
pub fn run(step: &str, command: &mut Command) -> Result<()> {
    let output = command
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .output()
        .with_context(|| format!("{step}: failed to start"))?;
    if !output.status.success() {
        std::io::stdout().write_all(&output.stdout)?;
        bail!("{step} failed: {}", output.status);
    }
    Ok(())
}
