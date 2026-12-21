use std::path::{Path, PathBuf};

use chrono::Utc;
use db::minecraft::JavaRuntime;
use db::{Database, Repository};
use uuid::Uuid;

use super::{locate, probe};
use crate::core::fs;
use crate::java::{JavaError, Runtime, RuntimeId, Source};

pub(crate) async fn list(db: &Database) -> Result<Vec<Runtime>, JavaError> {
    Ok(db
        .java_runtimes()
        .all()
        .await?
        .into_iter()
        .filter_map(runtime)
        .collect())
}

#[tracing::instrument(skip(db, probe_dir), fields(path = %path.display()))]
pub(crate) async fn add(
    db: &Database,
    probe_dir: &Path,
    path: &Path,
) -> Result<Runtime, JavaError> {
    let executable = resolve(path).await?;
    let stored = executable
        .to_str()
        .ok_or_else(|| JavaError::InvalidRuntime {
            path: executable.clone(),
            reason: "path is not valid UTF-8".to_owned(),
        })?;

    if let Some(existing) = list(db)
        .await?
        .into_iter()
        .find(|runtime| runtime.executable == executable)
    {
        tracing::info!(id = %existing.id, "custom runtime already added");
        return Ok(existing);
    }

    let report = probe(&executable, probe_dir).await?;
    let row = JavaRuntime {
        id: Uuid::new_v4(),
        path: stored.to_owned(),
        major: report.major,
        version: report.version,
        vendor: report.vendor,
        arch: report.arch.to_string(),
        added_at: Utc::now(),
    };
    db.java_runtimes().insert(&row).await?;
    tracing::info!(id = %row.id, executable = %executable.display(), major = row.major, "custom runtime added");
    runtime(row).ok_or_else(|| JavaError::InvalidRuntime {
        path: executable,
        reason: "unsupported architecture".to_owned(),
    })
}

#[tracing::instrument(skip(db))]
pub(crate) async fn remove(db: &Database, id: &RuntimeId) -> Result<(), JavaError> {
    let not_found = || JavaError::NotFound(id.clone());
    let uuid = id.custom_id().ok_or_else(not_found)?;
    if !db.java_runtimes().delete(&uuid).await? {
        return Err(not_found());
    }
    tracing::info!("custom runtime removed");
    Ok(())
}

async fn resolve(path: &Path) -> Result<PathBuf, JavaError> {
    let invalid = |reason: String| JavaError::InvalidRuntime {
        path: path.to_path_buf(),
        reason,
    };
    let canonical = fs::canonical(path)
        .await
        .map_err(|error| invalid(error.to_string()))?;
    let metadata = tokio::fs::metadata(&canonical)
        .await
        .map_err(|error| invalid(error.to_string()))?;
    if metadata.is_file() {
        return Ok(canonical);
    }
    let relative = locate(&canonical)
        .await
        .ok_or_else(|| invalid("no java executable found".to_owned()))?;
    Ok(canonical.join(relative))
}

fn runtime(row: JavaRuntime) -> Option<Runtime> {
    let arch = row
        .arch
        .parse()
        .inspect_err(|_| tracing::warn!(id = %row.id, arch = %row.arch, "skipping custom runtime with unknown architecture"))
        .ok()?;
    let executable = PathBuf::from(row.path);
    if !executable.is_file() {
        tracing::warn!(id = %row.id, executable = %executable.display(), "custom runtime executable is missing");
    }
    Some(Runtime {
        id: RuntimeId::custom(row.id),
        source: Source::Custom,
        major: row.major,
        version: row.version,
        vendor: row.vendor,
        arch,
        executable,
    })
}
