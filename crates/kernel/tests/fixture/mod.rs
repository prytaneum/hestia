use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use kernel::{content, instances, servers, Builtin, Descriptor, Services};

#[allow(dead_code)]
pub struct Content;

impl Builtin for Content {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "content",
            name: "Content",
            provides: Some(content::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}

#[allow(dead_code)]
pub struct Instances;

impl Builtin for Instances {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "instances",
            name: "Instances",
            provides: Some(instances::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}

#[allow(dead_code)]
pub struct Servers;

impl Builtin for Servers {
    fn descriptor(&self) -> Descriptor {
        Descriptor {
            id: "servers",
            name: "Servers",
            provides: Some(servers::PACKAGE),
            requires: &[],
        }
    }

    fn enable(&self) -> anyhow::Result<()> {
        Ok(())
    }

    fn disable(&self) {}
}

pub fn png(width: u32, height: u32) -> Vec<u8> {
    [
        &b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"[..],
        &width.to_be_bytes(),
        &height.to_be_bytes(),
        &[8, 6, 0, 0, 0],
    ]
    .concat()
}

pub fn scratch() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

pub fn wasm(component: PathBuf) -> Vec<u8> {
    std::fs::read(component).expect("read the guest component")
}

pub fn guest(name: &str) -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| build("guest"))
        .join(format!("{name}.wasm"))
}

pub fn service_guest(name: &str) -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| build("guest-services"))
        .join(format!("{name}.wasm"))
}

// Every guest workspace shares one target directory, so their common dependencies compile once.
fn build(workspace: &str) -> PathBuf {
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

pub struct Files(pub PathBuf);

impl Services for Files {
    fn data_dir(&self, plugin: &str) -> Option<PathBuf> {
        Some(kernel::sandbox_root(&self.0).join(plugin))
    }

    fn state_dir(&self, plugin: &str) -> Option<PathBuf> {
        Some(self.0.join("plugins").join(plugin))
    }
}

pub const SERVERS_MANIFEST: &str = r#"
[permissions."servers:console"]
optional = true
[permissions."servers:restore"]
optional = true
[permissions."servers:files-read"]
paths = ["mods", "config/app.toml"]
[permissions."servers:files"]
paths = ["mods"]
[permissions."servers:patch"]
jvm = ["-Xmx", "-XX:MaxGCPauseMillis"]
"#;

pub const SERVERS_COMMANDS: &[&str] = &[
    "status",
    "save-restart-task",
    "save-command-task",
    "save-backup-task",
    "backup",
    "restore",
    "say",
    "files-ok",
    "files-outside",
    "files-escape",
    "files-secret",
];
