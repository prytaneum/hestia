use std::path::PathBuf;
use std::process::Command;

/// The frame's bootstrap is `@hestia/ui`'s `boot.ts`, which the scheme handler inlines. It
/// imports nothing at run time, so bundling it needs no `node_modules`.
fn bundle_frame_bootstrap() {
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("boot.js");
    println!("cargo:rerun-if-changed=../../packages/ui/src");
    let status = Command::new("bun")
        .current_dir("../../packages/ui")
        .args(["build", "src/boot.ts", "--minify", "--outfile"])
        .arg(&out)
        .status()
        .expect("bun is needed to bundle the plugin frame bootstrap");
    assert!(
        status.success(),
        "bundling the plugin frame bootstrap failed"
    );
}

fn main() {
    bundle_frame_bootstrap();
    tauri_build::build()
}
