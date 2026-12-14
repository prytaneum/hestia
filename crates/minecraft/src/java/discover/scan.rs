use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use std::{env, fs};

use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use super::{locate, probe};
use crate::java::{Runtime, RuntimeId, Source};

const CONCURRENCY: usize = 8;

#[tracing::instrument(level = "debug", skip_all)]
pub(crate) async fn scan(probe_dir: &Path, known: &HashSet<PathBuf>) -> Vec<Runtime> {
    let started = Instant::now();
    let candidates = tokio::task::spawn_blocking(collect)
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()));
    tracing::debug!(
        homes = candidates.homes.len(),
        executables = candidates.executables.len(),
        "java candidates collected"
    );

    let mut executables = BTreeSet::new();
    for home in &candidates.homes {
        if let Some(relative) = locate(home).await
            && let Ok(executable) = tokio::fs::canonicalize(home.join(relative)).await
        {
            executables.insert(executable);
        }
    }
    for executable in &candidates.executables {
        match tokio::fs::canonicalize(executable).await {
            Ok(resolved) if resolved.file_name() == executable.file_name() => {
                executables.insert(resolved);
            }
            Ok(resolved) => tracing::debug!(
                candidate = %executable.display(),
                resolved = %resolved.display(),
                "skipping java shim"
            ),
            Err(_) => {}
        }
    }
    executables.retain(|executable| !known.contains(executable));

    let limit = Arc::new(Semaphore::new(CONCURRENCY));
    let mut probes = JoinSet::new();
    for executable in executables {
        let (limit, probe_dir) = (limit.clone(), probe_dir.to_path_buf());
        probes.spawn(async move {
            let _permit = limit.acquire_owned().await.ok()?;
            match probe(&executable, &probe_dir).await {
                Ok(report) => Some(Runtime {
                    id: RuntimeId::detected(&executable),
                    source: Source::Detected,
                    major: report.major,
                    version: report.version,
                    vendor: report.vendor,
                    arch: report.arch,
                    executable,
                }),
                Err(error) => {
                    tracing::debug!(executable = %executable.display(), %error, "skipping java candidate");
                    None
                }
            }
        });
    }

    let mut runtimes: Vec<Runtime> = probes.join_all().await.into_iter().flatten().collect();
    runtimes.sort_by(|a, b| {
        b.major
            .cmp(&a.major)
            .then_with(|| a.executable.cmp(&b.executable))
    });
    tracing::info!(found = runtimes.len(), elapsed = ?started.elapsed(), "system java detection finished");
    runtimes
}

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

fn collect() -> Candidates {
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
