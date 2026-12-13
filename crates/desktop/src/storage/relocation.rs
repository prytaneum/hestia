use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use common::error::ErrorPayload;
use serde::Serialize;
use storage::relocate::{self, Progress};
use storage::{Bootstrap, HomeLock, Layout, Roots};
use tauri::{AppHandle, Emitter};

pub const PROGRESS_EVENT: &str = "storage:move-progress";
const EMIT_INTERVAL: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum MoveStatus {
    Running { done: u64, total: u64 },
    Failed { error: ErrorPayload },
}

pub struct Relocation {
    from: PathBuf,
    to: PathBuf,
    status: Mutex<MoveStatus>,
}

impl Relocation {
    pub fn new(from: PathBuf, to: PathBuf) -> Self {
        Self {
            from,
            to,
            status: Mutex::new(MoveStatus::Running { done: 0, total: 0 }),
        }
    }

    pub fn from(&self) -> &Path {
        &self.from
    }

    pub fn to(&self) -> &Path {
        &self.to
    }

    pub fn status(&self) -> MoveStatus {
        self.status
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn set(&self, app: &AppHandle, status: MoveStatus) {
        *self.status.lock().unwrap_or_else(PoisonError::into_inner) = status.clone();
        let _ = app.emit(PROGRESS_EVENT, status);
    }
}

pub fn spawn(
    app: AppHandle,
    relocation: Arc<Relocation>,
    roots: Roots,
    bootstrap: Bootstrap,
    lock: HomeLock,
) {
    std::thread::spawn(move || run(&app, &relocation, &roots, bootstrap, lock));
}

fn run(
    app: &AppHandle,
    relocation: &Relocation,
    roots: &Roots,
    mut bootstrap: Bootstrap,
    lock: HomeLock,
) {
    let from = Layout::new(relocation.from());
    let to = Layout::new(relocation.to());

    tracing::info!(from = %from.root().display(), to = %to.root().display(), "moving home");
    let started = Instant::now();
    let mut last_emit: Option<Instant> = None;
    let result = relocate::relocate(&from, &to, |Progress { done, total }| {
        if done == total || last_emit.is_none_or(|at| at.elapsed() >= EMIT_INTERVAL) {
            last_emit = Some(Instant::now());
            relocation.set(app, MoveStatus::Running { done, total });
        }
    })
    .and_then(|()| {
        bootstrap.home = roots.pointer(to.root());
        bootstrap.pending = None;
        bootstrap.write(&roots.bootstrap())
    });

    match result {
        Ok(()) => {
            tracing::info!(elapsed = ?started.elapsed(), "home moved");
            drop(lock);
            if let Err(error) = relocate::cleanup(&from) {
                tracing::warn!(path = %from.root().display(), %error, "failed to clean up old home");
            }
            app.restart();
        }
        Err(error) => {
            tracing::error!(%error, "home move failed, rolling back");
            if let Err(rollback) = relocate::rollback(&from, &to) {
                tracing::error!(path = %to.root().display(), error = %rollback, "rollback failed");
            }
            bootstrap.pending = None;
            if let Err(write) = bootstrap.write(&roots.bootstrap()) {
                tracing::error!(error = %write, "failed to clear pending move");
            }
            relocation.set(
                app,
                MoveStatus::Failed {
                    error: error.into(),
                },
            );
        }
    }
}
