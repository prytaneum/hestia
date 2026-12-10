//! Where Hestia's data and binaries live.

use std::fs;
use std::path::{Path, PathBuf};

fn env_path(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// A shipped build splits its binaries between the root (shell, tray) and `bin/`
/// (CLI, daemon); cargo puts test binaries in `deps/`, and they must agree with the
/// ones they exercise.
fn layout_root(dir: &Path) -> &Path {
    use std::ffi::OsStr;

    match dir.file_name() {
        Some(name) if name == OsStr::new("bin") || name == OsStr::new("deps") => {
            dir.parent().unwrap_or(dir)
        }
        _ => dir,
    }
}

#[cfg(any(feature = "portable", debug_assertions))]
fn install_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    Some(layout_root(exe.parent()?).to_path_buf())
}

/// Locate another binary of this build: beside the running one, at the layout
/// root, or in the root's `bin/`. `names` are tried in order.
pub fn sibling_binary(names: &[&str]) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.to_path_buf();
    let root = layout_root(&dir).to_path_buf();
    names.iter().find_map(|name| {
        [dir.join(name), root.join(name), root.join("bin").join(name)]
            .into_iter()
            .find(|candidate| candidate.is_file())
    })
}

/// A short stable tag, since a per-install name must fit a unix socket path (~108 bytes).
/// FNV-1a: `DefaultHasher`'s output is unstable across Rust releases.
pub fn path_tag(path: &Path) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Which install this is, for what must not be shared between installs (the daemon endpoint
/// above all). Portable and debug builds are tagged by their own data directory; `None` is a
/// build using the per-user one.
#[cfg(any(feature = "portable", debug_assertions))]
pub fn install_scope() -> Option<String> {
    install_root().map(|root| scope_of(&root))
}

/// Canonical: Windows reports the exe path in whatever case and form it was launched by.
#[cfg(any(feature = "portable", debug_assertions))]
fn scope_of(root: &Path) -> String {
    let root = fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    path_tag(&root.join("data"))
}

#[cfg(not(any(feature = "portable", debug_assertions)))]
pub fn install_scope() -> Option<String> {
    None
}

/// The platform default, never redirected: it holds the persisted-home pointer. Portable and
/// debug builds keep their data inside the build's layout, never the per-user directory.
fn platform_data_home() -> PathBuf {
    #[cfg(any(feature = "portable", debug_assertions))]
    {
        if let Some(root) = install_root() {
            return root.join("data");
        }
    }
    #[cfg(windows)]
    {
        if let Some(appdata) = env_path("APPDATA") {
            return appdata.join("Hestia");
        }
        if let Some(profile) = env_path("USERPROFILE") {
            return profile.join("AppData").join("Roaming").join("Hestia");
        }
    }
    #[cfg(not(windows))]
    {
        if let Some(home) = env_path("HOME") {
            return home.join(".hestia");
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn pointer_file() -> PathBuf {
    platform_data_home().join("home")
}

fn read_pointer() -> Option<PathBuf> {
    let contents = fs::read_to_string(pointer_file()).ok()?;
    for line in contents.lines() {
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    None
}

/// `override_dir`, else `$HESTIA_HOME`, else the persisted pointer, else the platform default.
pub fn data_home(override_dir: Option<&Path>) -> PathBuf {
    if let Some(dir) = override_dir {
        if !dir.as_os_str().is_empty() {
            return dir.to_path_buf();
        }
    }
    if let Some(env) = env_path("HESTIA_HOME") {
        return env;
    }
    if let Some(pointer) = read_pointer() {
        return pointer;
    }
    platform_data_home()
}

/// An empty path removes the pointer, reverting to the platform default.
pub fn set_persisted_home(dir: &Path) -> std::io::Result<()> {
    let pointer = pointer_file();
    if dir.as_os_str().is_empty() {
        match fs::remove_file(&pointer) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    } else {
        if let Some(parent) = pointer.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&pointer, format!("{}\n", dir.display()))
    }
}

pub fn config_path(override_dir: Option<&Path>) -> PathBuf {
    data_home(override_dir).join("config.json")
}

pub fn log_dir(override_dir: Option<&Path>) -> PathBuf {
    data_home(override_dir).join("logs")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_binary_of_one_layout_agrees_on_the_root() {
        for (dir, root) in [
            ("/opt/hestia", "/opt/hestia"),
            ("/opt/hestia/bin", "/opt/hestia"),
            ("/opt/hestia/deps", "/opt/hestia"),
            ("/opt/hestia/binaries", "/opt/hestia/binaries"),
        ] {
            assert_eq!(layout_root(Path::new(dir)), Path::new(root), "{dir}");
        }
    }

    #[test]
    fn a_contained_build_is_scoped_by_the_root_of_the_data_home_it_resolves() {
        let root = platform_data_home().parent().unwrap().to_path_buf();
        assert_eq!(install_scope(), Some(scope_of(&root)));
    }

    #[test]
    fn every_spelling_of_one_root_is_one_scope() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("bin")).unwrap();
        let detour = root.path().join("bin").join("..");
        assert_eq!(scope_of(root.path()), scope_of(&detour));
    }
}
