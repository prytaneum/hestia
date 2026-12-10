use std::path::{Path, PathBuf};

pub fn crates() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

pub fn packages() -> [(&'static str, PathBuf); 6] {
    let wit = |dir: &str| crates().join(dir);
    [
        ("hestia:kernel", wit("sdk/wit/kernel")),
        ("hestia:game", wit("host/src/api/game/wit")),
        ("hestia:probe", wit("host/src/api/probe/wit")),
        ("hestia:instances", wit("host/src/api/instances/wit")),
        ("hestia:servers", wit("host/src/api/servers/wit")),
        ("hestia:content", wit("host/src/api/content/wit")),
    ]
}
