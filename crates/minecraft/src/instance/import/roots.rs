use std::env;
use std::path::PathBuf;

pub(super) fn data_dir() -> Option<PathBuf> {
    if cfg!(windows) {
        return env::var_os("APPDATA").map(PathBuf::from);
    }
    let home = env::home_dir()?;
    if cfg!(target_os = "macos") {
        return Some(home.join("Library").join("Application Support"));
    }
    Some(
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .unwrap_or_else(|| home.join(".local").join("share")),
    )
}

pub(super) fn flatpak(app: &str, name: &str) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    Some(
        env::home_dir()?
            .join(".var")
            .join("app")
            .join(app)
            .join("data")
            .join(name),
    )
}

pub(super) fn app_bundle(name: &str) -> Option<PathBuf> {
    cfg!(target_os = "macos").then(|| {
        PathBuf::from("/Applications")
            .join(format!("{name}.app"))
            .join("Data")
    })
}
