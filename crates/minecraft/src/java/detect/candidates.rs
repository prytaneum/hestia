use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const USER_ROOTS: &[&str] = &[
    ".jdks",
    ".sdkman/candidates/java",
    ".asdf/installs/java",
    ".local/share/mise/installs/java",
    ".gradle/jdks",
];

#[derive(Debug, Default)]
pub(super) struct Candidates {
    pub homes: Vec<PathBuf>,
    pub executables: Vec<PathBuf>,
}

impl Candidates {
    pub(super) fn home(&mut self, dir: impl Into<PathBuf>) {
        self.homes.push(dir.into());
    }

    pub(super) fn root(&mut self, dir: impl AsRef<Path>) {
        self.homes.extend(children(dir.as_ref()));
    }

    pub(super) fn minecraft_runtime(&mut self, dir: impl AsRef<Path>) {
        for component in children(dir.as_ref()) {
            let Some(name) = component.file_name().map(ToOwned::to_owned) else {
                continue;
            };
            for platform in children(&component) {
                self.homes.push(platform.join(&name));
            }
        }
    }
}

pub(super) fn collect() -> Candidates {
    let mut candidates = Candidates::default();

    if let Some(java_home) = env::var_os("JAVA_HOME") {
        candidates.home(java_home);
    }
    if let Some(path) = env::var_os("PATH") {
        let name = if cfg!(windows) { "java.exe" } else { "java" };
        candidates.executables.extend(
            env::split_paths(&path)
                .map(|dir| dir.join(name))
                .filter(|candidate| candidate.is_file()),
        );
    }

    let home = env::home_dir();
    if let Some(home) = &home {
        for root in USER_ROOTS {
            candidates.root(home.join(root));
        }
    }

    #[cfg(target_os = "linux")]
    super::linux::add(&mut candidates, home.as_deref());
    #[cfg(target_os = "macos")]
    super::macos::add(&mut candidates, home.as_deref());
    #[cfg(windows)]
    super::windows::add(&mut candidates);

    candidates
}

pub(super) fn children(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect()
        })
        .unwrap_or_default()
}
