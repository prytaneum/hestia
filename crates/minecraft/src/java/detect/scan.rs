use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use super::candidates;
use crate::java::{Runtime, RuntimeId, Source, locate, probe};

const CONCURRENCY: usize = 8;

#[tracing::instrument(level = "debug", skip_all)]
pub(crate) async fn scan(probe_dir: &Path, known: &HashSet<PathBuf>) -> Vec<Runtime> {
    let started = Instant::now();
    let candidates = tokio::task::spawn_blocking(candidates::collect)
        .await
        .unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()));
    tracing::debug!(
        homes = candidates.homes.len(),
        executables = candidates.executables.len(),
        "java candidates collected"
    );

    let mut executables = BTreeSet::new();
    for home in &candidates.homes {
        if let Some(relative) = locate::locate(home).await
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
            match probe::probe(&executable, &probe_dir).await {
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
