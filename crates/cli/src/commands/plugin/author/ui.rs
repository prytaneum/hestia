use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};

use super::project::Profile;

pub const SOURCE: &str = "ui-src";

pub fn present(dir: &Path) -> bool {
    dir.join(SOURCE).join("package.json").is_file()
}

fn bun(source: &Path, args: &[&str], profile: Profile) -> Result<()> {
    let developing = matches!(profile, Profile::Dev);
    let status = Command::new("bun")
        .args(args)
        .current_dir(source)
        .env("HESTIA_DEV", if developing { "1" } else { "0" })
        .status()
        .context("cannot run bun; the UI module is built with it")?;
    match status.success() {
        true => Ok(()),
        false => bail!("`bun {}` failed", args.join(" ")),
    }
}

/// Builds `ui-src/` into the project's `ui/`; the dev profile has the Vite plugin write source maps.
pub fn build(dir: &Path, profile: Profile) -> Result<()> {
    tracing::info!(dir = %dir.display(), "building the UI module");
    let source = dir.join(SOURCE);
    if !source.join("node_modules").is_dir() {
        bun(&source, &["install"], profile)?;
    }
    bun(&source, &["run", "build"], profile)
}
