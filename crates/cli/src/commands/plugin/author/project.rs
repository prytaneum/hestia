use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{bail, Context, Result};
use clap::Args;
use kernel::{Bundle, Icon, Manifest, Readme};

use super::ui;

pub const MANIFEST: &str = "plugin.toml";
pub const COMPONENT: &str = "plugin.wasm";
pub const LOCK: &str = "plugin.grant";
const TARGET: &str = "wasm32-wasip2";

#[derive(Args, Clone)]
pub struct Where {
    /// The project directory
    #[arg(default_value = ".")]
    pub dir: PathBuf,
    /// Use this built component instead of building one
    #[arg(long, value_name = "FILE")]
    pub wasm: Option<PathBuf>,
}

pub struct Source {
    pub dir: PathBuf,
    pub manifest: Vec<u8>,
    pub wasm: Option<Vec<u8>>,
    pub icon: Option<Icon>,
    pub readme: Option<Readme>,
    pub bundle: Bundle,
}

impl Where {
    /// A project has a component when it has a `Cargo.toml` (or `--wasm`) and a UI module when it
    /// has a `ui-src/`; what it builds is what the package will hold.
    pub fn load(&self) -> Result<Source> {
        let dir = std::fs::canonicalize(&self.dir)
            .with_context(|| format!("cannot read {}", self.dir.display()))?;
        let manifest = read(&dir.join(MANIFEST))?;
        let (icon, readme) = match std::str::from_utf8(&manifest)
            .ok()
            .and_then(|text| Manifest::parse(text).ok())
        {
            Some(parsed) => (
                Icon::project(&dir, &parsed)?,
                Readme::project(&dir, &parsed)?,
            ),
            None => (None, None),
        };
        let wasm = match &self.wasm {
            Some(file) => Some(read(file)?),
            None if dir.join("Cargo.toml").is_file() => {
                Some(read(&build(&dir, Profile::Release)?)?)
            }
            None => None,
        };
        if ui::present(&dir) {
            ui::build(&dir, Profile::Release)?;
        }
        Ok(Source {
            bundle: Bundle::read_dir(&dir)?,
            dir,
            manifest,
            wasm,
            icon,
            readme,
        })
    }
}

pub fn build_all(dir: &Path, profile: Profile) -> Result<()> {
    if dir.join("Cargo.toml").is_file() {
        build(dir, profile)?;
    }
    if ui::present(dir) {
        ui::build(dir, profile)?;
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))
}

#[derive(Clone, Copy)]
pub enum Profile {
    Release,
    Dev,
}

// The variables a `cargo run` of Hestia exports would pin the build to Hestia's own toolchain.
pub fn cargo(dir: &Path) -> Command {
    let mut cargo = Command::new("cargo");
    cargo
        .current_dir(dir)
        .env_remove("CARGO")
        .env_remove("RUSTUP_TOOLCHAIN");
    cargo
}

pub fn build(dir: &Path, profile: Profile) -> Result<PathBuf> {
    tracing::info!(dir = %dir.display(), "building the plugin");
    let mut command = cargo(dir);
    command.args([
        "build",
        "--release",
        "--target",
        TARGET,
        "--message-format=json-render-diagnostics",
    ]);
    if matches!(profile, Profile::Dev) {
        command.args([
            "--config",
            "profile.release.lto=false",
            "--config",
            "profile.release.strip=false",
        ]);
    }
    let mut cargo = command
        .stdout(Stdio::piped())
        .spawn()
        .context("cannot run cargo")?;
    let manifest_path = std::fs::canonicalize(dir.join("Cargo.toml"))?;
    let mut built = None;
    let stdout = cargo.stdout.take().context("cargo has no output")?;
    for line in BufReader::new(stdout).lines() {
        let Ok(message) = serde_json::from_str::<serde_json::Value>(&line?) else {
            continue;
        };
        let ours = message["manifest_path"]
            .as_str()
            .and_then(|path| std::fs::canonicalize(path).ok())
            .is_some_and(|path| path == manifest_path);
        let cdylib = message["target"]["kind"]
            .as_array()
            .is_some_and(|kinds| kinds.iter().any(|kind| kind == "cdylib"));
        let file = message["filenames"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|name| name.as_str())
            .find(|name| name.ends_with(".wasm"));
        if let (true, true, Some(file)) = (ours, cdylib, file) {
            built = Some(PathBuf::from(file));
        }
    }
    if !cargo.wait()?.success() {
        bail!("the build failed");
    }
    let built = built.with_context(|| format!("the build produced no .wasm for {TARGET}"))?;
    let component = dir.join(COMPONENT);
    std::fs::copy(&built, &component)
        .with_context(|| format!("cannot copy {} to {}", built.display(), component.display()))?;
    Ok(component)
}
