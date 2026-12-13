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
            drop(lock);
            if let Err(error) = relocate::cleanup(&from) {
                eprintln!("failed to clean up {}: {error}", from.root().display());
            }
            app.restart();
        }
        Err(error) => {
            if let Err(rollback) = relocate::rollback(&from, &to) {
                eprintln!(
                    "failed to roll back move to {}: {rollback}",
                    to.root().display()
                );
            }
            bootstrap.pending = None;
            if let Err(write) = bootstrap.write(&roots.bootstrap()) {
                eprintln!("failed to clear pending move: {write}");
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
