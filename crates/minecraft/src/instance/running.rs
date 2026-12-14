use std::io::ErrorKind;
use std::path::Path;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

use super::InstanceError;

const FILE_NAME: &str = ".running";
const START_TOLERANCE_SECS: u64 = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningMarker {
    pub pid: u32,
    pub started_at: DateTime<Utc>,
    #[serde(default)]
    pub memory_max: Option<u32>,
    #[serde(default)]
    process_start: Option<u64>,
}

impl RunningMarker {
    pub(crate) async fn new(pid: u32, memory_max: u32) -> Self {
        let process_start = tokio::task::spawn_blocking(move || process_start(pid))
            .await
            .ok()
            .flatten();
        Self {
            pid,
            started_at: Utc::now(),
            memory_max: Some(memory_max),
            process_start,
        }
    }

    pub(crate) async fn read(dir: &Path) -> Option<Self> {
        let path = dir.join(FILE_NAME);
        let bytes = match tokio::fs::read(&path).await {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return None,
            Err(error) => {
                tracing::warn!(path = %path.display(), %error, "failed to read running marker");
                return None;
            }
        };
        serde_json::from_slice(&bytes)
            .inspect_err(
                |error| tracing::warn!(path = %path.display(), %error, "invalid running marker"),
            )
            .ok()
    }

    pub(crate) async fn write(&self, dir: &Path) -> Result<(), InstanceError> {
        let path = dir.join(FILE_NAME);
        let bytes =
            serde_json::to_vec(self).map_err(|error| InstanceError::Internal(error.to_string()))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(InstanceError::io(&path))
    }

    pub(crate) async fn remove(dir: &Path) {
        let path = dir.join(FILE_NAME);
        if let Err(error) = tokio::fs::remove_file(&path).await
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!(path = %path.display(), %error, "failed to remove running marker");
        }
    }

    pub(crate) async fn alive(&self) -> bool {
        let marker = self.clone();
        tokio::task::spawn_blocking(move || marker.alive_blocking())
            .await
            .unwrap_or(false)
    }

    pub(crate) async fn kill(&self) -> bool {
        let marker = self.clone();
        tokio::task::spawn_blocking(move || {
            let Some(system) = refreshed(marker.pid) else {
                return false;
            };
            system
                .process(Pid::from_u32(marker.pid))
                .filter(|process| marker.matches(process.start_time()))
                .is_some_and(sysinfo::Process::kill)
        })
        .await
        .unwrap_or(false)
    }

    fn alive_blocking(&self) -> bool {
        refreshed(self.pid).is_some_and(|system| {
            system
                .process(Pid::from_u32(self.pid))
                .is_some_and(|process| self.matches(process.start_time()))
        })
    }

    fn matches(&self, start: u64) -> bool {
        self.process_start
            .is_none_or(|expected| expected.abs_diff(start) <= START_TOLERANCE_SECS)
    }
}

fn process_start(pid: u32) -> Option<u64> {
    refreshed(pid)?
        .process(Pid::from_u32(pid))
        .map(sysinfo::Process::start_time)
}

fn refreshed(pid: u32) -> Option<System> {
    let mut system = System::new()
        .inspect_err(|error| tracing::warn!(%error, "process information unavailable"))
        .ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[Pid::from_u32(pid)]),
        true,
        ProcessRefreshKind::nothing(),
    );
    Some(system)
}
