use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, OnceLock};

use kernel::{Limits, Plugins, Sandbox, Services};
use proto::plugin::{Choice, PluginState};

const HOSTS: &str = "[permissions.\"network:connect\"]\nhosts = [\"cdn.example.test\", \"img.example.test\"]\nunhashed = [\"img.example.test\"]\n";

fn scratch() -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
}

fn component(name: &str) -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let target = scratch().join("guest");
            let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../kernel/tests/guest-services/Cargo.toml");
            let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
                .args([
                    "build",
                    "--release",
                    "--locked",
                    "--target",
                    "wasm32-wasip2",
                ])
                .arg("--manifest-path")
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
        })
        .join(format!("{name}.wasm"))
}

struct Files(PathBuf);

impl Services for Files {
    fn data_dir(&self, plugin: &str) -> Option<PathBuf> {
        Some(kernel::sandbox_root(&self.0).join(plugin))
    }

    fn state_dir(&self, plugin: &str) -> Option<PathBuf> {
        Some(self.0.join("plugins").join(plugin))
    }
}

pub fn plugins(home: &Path) -> Arc<Plugins> {
    plugins_with(home, Vec::new())
}

pub fn plugins_with(home: &Path, builtins: Vec<Arc<dyn kernel::Builtin>>) -> Arc<Plugins> {
    let sandbox = Sandbox::new(
        scratch().join("plugin-cache"),
        &scratch().join("plugin-cache.key"),
        Limits::default(),
    )
    .expect("sandbox")
    .with_services(Arc::new(Files(home.to_owned())));
    Arc::new(
        Plugins::new(home, builtins, Some(Arc::new(sandbox)))
            .expect("plugins")
            .with_developer(true),
    )
}

pub async fn install(plugins: &Plugins, home: &Path, id: &str, guest: &str) {
    let dir = home.join("pkg").join(id);
    std::fs::create_dir_all(&dir).expect("package dir");
    std::fs::write(
        dir.join("plugin.toml"),
        format!("id = \"{id}\"\nname = \"{id}\"\nversion = \"0.1.0\"\n{HOSTS}"),
    )
    .expect("manifest");
    std::fs::copy(component(guest), dir.join("plugin.wasm")).expect("component");
    let inspection = plugins.inspect(&dir).await.expect("inspect");
    let info = plugins
        .install(&dir, &inspection.approval_digest, Choice::default())
        .await
        .expect("install");
    assert_eq!(info.state, PluginState::Enabled);
}
