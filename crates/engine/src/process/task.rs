//! Running a program to completion under the supervisor, so no step that shells
//! out spawns a bare child.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use proto::process::{LogSource, ProcessSpec, ProcessState};

use super::ProcessSupervisor;
use crate::cancel::Job;

const POLL: Duration = Duration::from_millis(250);

pub struct Task<'a> {
    /// One id is one run: a task started while an identical id is still running
    /// joins it rather than starting a second.
    pub id: String,
    pub program: &'a Path,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    /// Stopped and treated as finished once this elapses.
    pub deadline: Duration,
}

impl ProcessSupervisor {
    /// Run `task` until it exits or outlives its deadline. Cancelling stops it
    /// through the supervisor, so the tools it spawned go with it, and returns
    /// only once it has exited: a cancelled job leaves no process still writing
    /// to the tree a retry would reuse.
    pub async fn run(&self, task: Task<'_>, job: &Job<'_>) -> Result<()> {
        let already_running = self
            .status(&task.id)
            .is_some_and(|p| p.state == ProcessState::Running);
        if !already_running {
            self.start(ProcessSpec {
                id: task.id.clone(),
                program: task.program.to_string_lossy().into_owned(),
                args: task.args,
                cwd: Some(task.cwd),
                log: LogSource::Capture,
                ..Default::default()
            })
            .await
            .map_err(|e| anyhow::anyhow!("cannot run {}: {e:?}", task.program.display()))?;
        }

        let started = Instant::now();
        loop {
            if job.is_cancelled() {
                if !self.stop_and_wait(std::slice::from_ref(&task.id)).await {
                    tracing::warn!(id = %task.id, "a cancelled task is still running");
                }
                job.check()?;
            }
            if started.elapsed() >= task.deadline {
                self.stop(&task.id);
                tracing::debug!(id = %task.id, "task timed out");
                return Ok(());
            }
            let info = self
                .status(&task.id)
                .with_context(|| format!("{} vanished while running", task.id))?;
            match info.state {
                ProcessState::Running => {}
                ProcessState::Killed => bail!("{} was stopped", task.id),
                ProcessState::Exited => {
                    tracing::debug!(id = %task.id, code = ?info.exit_code, "task exited");
                    return Ok(());
                }
            }
            tokio::time::sleep(POLL).await;
        }
    }
}
