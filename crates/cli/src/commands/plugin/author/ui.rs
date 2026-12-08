use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use anyhow::{bail, Context, Result};
use kernel::{Manifest, DEFAULT_ENTRY, MODULE};

use super::project::{Profile, MANIFEST};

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

fn remove_stale(dir: &Path) -> Result<()> {
    let manifest = std::fs::read_to_string(dir.join(MANIFEST))
        .ok()
        .and_then(|text| Manifest::parse(&text).ok());
    let entry = manifest
        .as_ref()
        .and_then(|manifest| manifest.ui_entry.as_deref())
        .unwrap_or(DEFAULT_ENTRY);
    for stale in [dir.join(entry), dir.join(MODULE)] {
        match std::fs::remove_file(&stale) {
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(error).with_context(|| format!("cannot remove {}", stale.display()));
            }
            _ => {}
        }
    }
    Ok(())
}

pub fn build(dir: &Path, profile: Profile) -> Result<()> {
    tracing::info!(dir = %dir.display(), "building the UI module");
    let source = dir.join(SOURCE);
    if !source.join("node_modules").is_dir() {
        bun(&source, &["install"], profile)?;
    }
    remove_stale(dir)?;
    bun(&source, &["run", "build"], profile)
}
