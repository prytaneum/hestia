use std::path::{Path, PathBuf};

pub fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn packages() -> [(&'static str, PathBuf); 6] {
    let wit = |dir: &str| crates().join(dir);
    [
        ("hestia:kernel", wit("sdk/wit/kernel")),
        ("hestia:game", wit("kernel/src/api/game/wit")),
        ("hestia:probe", wit("kernel/src/api/probe/wit")),
        ("hestia:instances", wit("kernel/src/api/instances/wit")),
        ("hestia:servers", wit("kernel/src/api/servers/wit")),
        ("hestia:content", wit("kernel/src/api/content/wit")),
    ]
}
