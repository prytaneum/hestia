use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use common::download::Progress;
use minecraft::java::{Java, RuntimeId};
use tauri::{AppHandle, Emitter, Manager};

use super::status::{InstallEvent, InstallStatus};

pub const PROGRESS_EVENT: &str = "java:install-progress";
const EMIT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Install,
    Update,
}

#[derive(Default)]
pub struct Installs {
    statuses: Mutex<HashMap<RuntimeId, InstallStatus>>,
}

impl Installs {
    pub fn statuses(&self) -> Vec<InstallEvent> {
        self.statuses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .map(|(id, status)| InstallEvent {
                id: id.clone(),
                status: status.clone(),
            })
            .collect()
    }

    pub fn start(&self, app: &AppHandle, id: RuntimeId, operation: Operation) {
        {
            let mut statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
            if matches!(statuses.get(&id), Some(InstallStatus::Running { .. })) {
                tracing::debug!(%id, "runtime install already running");
                return;
            }
            statuses.insert(id.clone(), InstallStatus::Running { done: 0, total: 0 });
        }
        self.emit(app, &id, InstallStatus::Running { done: 0, total: 0 });

        let app = app.clone();
        tauri::async_runtime::spawn(async move { run(&app, id, operation).await });
    }

    pub fn dismiss(&self, id: &RuntimeId) {
        let mut statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
        if matches!(statuses.get(id), Some(InstallStatus::Failed { .. })) {
            statuses.remove(id);
        }
    }

    fn set(&self, app: &AppHandle, id: &RuntimeId, status: InstallStatus) {
        {
            let mut statuses = self.statuses.lock().unwrap_or_else(PoisonError::into_inner);
            if matches!(status, InstallStatus::Completed { .. }) {
                statuses.remove(id);
            } else {
                statuses.insert(id.clone(), status.clone());
            }
        }
        self.emit(app, id, status);
    }

    fn emit(&self, app: &AppHandle, id: &RuntimeId, status: InstallStatus) {
        let _ = app.emit(
            PROGRESS_EVENT,
            InstallEvent {
                id: id.clone(),
                status,
            },
        );
    }
}

#[tracing::instrument(skip(app), fields(%id))]
async fn run(app: &AppHandle, id: RuntimeId, operation: Operation) {
    let java = app.state::<Java>();
    let installs = app.state::<Installs>();

    let mut last_emit: Option<Instant> = None;
    let on_progress = |progress: Progress| {
        let finished = progress.done_files == progress.total_files;
        if finished || last_emit.is_none_or(|at| at.elapsed() >= EMIT_INTERVAL) {
            last_emit = Some(Instant::now());
            installs.set(
                app,
                &id,
                InstallStatus::Running {
                    done: progress.done_bytes,
                    total: progress.total_bytes,
                },
            );
        }
    };

    let result = match operation {
        Operation::Install => java.install(&id, on_progress).await,
        Operation::Update => java.update(&id, on_progress).await,
    };
    match result {
        Ok(runtime) => installs.set(app, &id, InstallStatus::Completed { runtime }),
        Err(error) => {
            tracing::warn!(%error, ?operation, "runtime install failed");
            installs.set(
                app,
                &id,
                InstallStatus::Failed {
                    error: error.into(),
                },
            );
        }
    }
}
