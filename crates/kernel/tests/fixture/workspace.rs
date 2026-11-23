use std::path::{Path, PathBuf};
use std::process::Command;

pub fn scratch() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

// Every guest workspace shares one target directory, so their common dependencies compile once.
pub(super) fn build(workspace: &str) -> PathBuf {
    let target = scratch().join("guest");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../kernel/tests")
        .join(workspace)
        .join("Cargo.toml");
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args([
            "build",
            "--release",
            "--locked",
            "--target",
            "wasm32-wasip2",
            "--manifest-path",
        ])
        .arg(manifest)
        .env("CARGO_TARGET_DIR", &target)
        .output()
        .expect("run cargo for the guest plugins");
    assert!(
        output.status.success(),
        "guest plugins failed to build:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    target.join("wasm32-wasip2/release")
}
