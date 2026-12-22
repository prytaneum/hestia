use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot, watch};

use super::shim::{Request, now};
use super::{LogLine, LogQuery, LogSource, Logs, ServerError, ServerStatus, Suggestions};

const LOG_CAPACITY: usize = 5_000;
const LOG_WAIT: Duration = Duration::from_secs(20);
const LOG_BATCH: Duration = Duration::from_millis(50);

pub(super) struct Session {
    state: Mutex<State>,
    changed: watch::Sender<()>,
}

#[derive(Default)]
struct State {
    status: ServerStatus,
    lines: VecDeque<LogLine>,
    next: u64,
    suspended: bool,
    restart: bool,
    stop: Option<String>,
    run: Option<mpsc::UnboundedSender<Request>>,
    completions: HashMap<u64, oneshot::Sender<Suggestions>>,
    last_completion: u64,
}

pub(super) type Requests = mpsc::UnboundedReceiver<Request>;

impl State {
    fn push(&mut self, at: u64, source: LogSource, text: String) -> u64 {
        let position = at.max(self.next);
        if self.lines.len() == LOG_CAPACITY {
            self.lines.pop_front();
        }
        self.lines.push_back(LogLine {
            position,
            source,
            text,
        });
        self.next = position + 1;
        position
    }

    fn command(&mut self, at: u64, command: String) -> u64 {
        if self.stop.as_deref() == Some(command.trim_start_matches('/')) {
            self.status = ServerStatus::Stopping;
        }
        self.push(at, LogSource::Command, command)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self {
            state: Mutex::default(),
            changed: watch::Sender::new(()),
        }
    }
}

impl Session {
    pub(super) fn status(&self) -> ServerStatus {
        self.lock().status.clone()
    }

    pub(super) fn begin(&self) -> Result<Requests, ServerError> {
        self.update(|state| {
            if state.status.is_active() {
                return Err(ServerError::Running);
            }
            let (sender, requests) = mpsc::unbounded_channel();
            state.status = ServerStatus::Preparing;
            state.suspended = false;
            state.restart = false;
            state.run = Some(sender);
            Ok(requests)
        })
    }

    pub(super) fn replay(&self) {
        self.update(|state| {
            state.lines.clear();
            state.next = 0;
        });
    }

    pub(super) fn launched(&self, stop: String) {
        self.update(|state| {
            state.stop = Some(stop);
            if state.status == ServerStatus::Preparing {
                state.status = ServerStatus::Starting;
            }
        });
    }

    pub(super) fn recover(&self, note: String) -> bool {
        self.update(|state| {
            let crashed = state.status == ServerStatus::Running;
            if crashed {
                state.status = ServerStatus::Preparing;
                state.push(now(), LogSource::Hestia, note);
            }
            crashed
        })
    }

    pub(super) fn restart(&self) -> bool {
        let active = self.update(|state| {
            state.restart = state.status.is_active();
            state.restart
        });
        if active {
            let _ = self.halt();
        }
        active
    }

    pub(super) fn restarting(&self) -> bool {
        self.update(|state| {
            let restart = std::mem::take(&mut state.restart);
            if restart {
                state.status = ServerStatus::Preparing;
                state.push(now(), LogSource::Hestia, "Restarting".to_owned());
            }
            restart
        })
    }

    pub(super) fn suspend(&self) {
        self.update(|state| {
            state.suspended = state.restart
                || (state.status.is_active() && state.status != ServerStatus::Stopping);
        });
        let _ = self.stop();
    }

    pub(super) fn suspended(&self) -> bool {
        self.lock().suspended
    }

    pub(super) fn finish(&self, status: ServerStatus, note: String) {
        self.update(|state| {
            state.status = status;
            state.run = None;
            state.completions.clear();
            state.push(now(), LogSource::Hestia, note);
        });
    }

    pub(super) fn note(&self, text: impl Into<String>) {
        self.update(|state| state.push(now(), LogSource::Hestia, text.into()));
    }

    pub(super) fn ready(&self) {
        self.update(|state| {
            if state.status == ServerStatus::Starting {
                state.status = ServerStatus::Running;
            }
        });
    }

    pub(super) fn output(&self, at: u64, text: String) {
        self.update(|state| state.push(at, LogSource::Server, text));
    }

    pub(super) fn replayed(&self, at: u64, command: String) {
        self.update(|state| state.command(at, command));
    }

    pub(super) fn command(&self, command: String) -> Result<u64, ServerError> {
        self.update(|state| {
            let (ServerStatus::Starting | ServerStatus::Running, Some(run)) =
                (&state.status, &state.run)
            else {
                return Err(ServerError::NotRunning);
            };
            let run = run.clone();
            let at = state.command(now(), command.clone());
            let _ = run.send(Request::Input { at, text: command });
            Ok(state.next)
        })
    }

    pub(super) fn complete(
        &self,
        text: String,
    ) -> Result<oneshot::Receiver<Suggestions>, ServerError> {
        let mut state = self.lock();
        let run = match (&state.status, &state.run) {
            (ServerStatus::Starting | ServerStatus::Running, Some(run)) => run.clone(),
            _ => return Err(ServerError::NotRunning),
        };
        let (sender, suggestions) = oneshot::channel();
        state.completions.retain(|_, pending| !pending.is_closed());
        state.last_completion += 1;
        let id = state.last_completion;
        state.completions.insert(id, sender);
        let _ = run.send(Request::Complete { id, text });
        Ok(suggestions)
    }

    pub(super) fn suggest(&self, id: u64, suggestions: Suggestions) {
        if let Some(pending) = self.lock().completions.remove(&id) {
            let _ = pending.send(suggestions);
        }
    }

    pub(super) fn stop(&self) -> Result<(), ServerError> {
        self.update(|state| state.restart = false);
        self.halt()
    }

    fn halt(&self) -> Result<(), ServerError> {
        self.update(|state| {
            if state.status == ServerStatus::Stopping {
                return Ok(());
            }
            let run = state.run.clone().ok_or(ServerError::NotRunning)?;
            let at = match (&state.status, state.stop.clone()) {
                (ServerStatus::Starting | ServerStatus::Running, Some(stop)) => {
                    state.push(now(), LogSource::Command, stop)
                }
                _ => now(),
            };
            state.status = ServerStatus::Stopping;
            let _ = run.send(Request::Stop { at });
            Ok(())
        })
    }

    pub(super) fn kill(&self) -> Result<(), ServerError> {
        self.update(|state| {
            state.restart = false;
            let run = state.run.as_ref().ok_or(ServerError::NotRunning)?;
            let _ = run.send(Request::Kill);
            state.status = ServerStatus::Stopping;
            Ok(())
        })
    }

    pub(super) async fn settled(&self) {
        let mut changed = self.changed.subscribe();
        while self.status().is_active() {
            let _ = changed.changed().await;
        }
    }

    pub(super) async fn logs(&self, query: LogQuery) -> Logs {
        let mut changed = self.changed.subscribe();
        let logs = self.read(query);
        if !query.wait || !logs.lines.is_empty() {
            return logs;
        }
        if let Ok(Ok(())) = tokio::time::timeout(LOG_WAIT, changed.changed()).await {
            tokio::time::sleep(LOG_BATCH).await;
        }
        self.read(query)
    }

    fn read(&self, query: LogQuery) -> Logs {
        let state = self.lock();
        let first = state.lines.front().map_or(0, |line| line.position);
        let skipped = match query.after.filter(|after| first <= *after) {
            Some(after) => state.lines.partition_point(|line| line.position < after),
            None => query.tail.map_or(0, |tail| {
                state
                    .lines
                    .len()
                    .saturating_sub(usize::try_from(tail).unwrap_or(usize::MAX))
            }),
        };
        Logs {
            status: state.status.clone(),
            lines: state.lines.iter().skip(skipped).cloned().collect(),
            next: state.next.max(query.after.unwrap_or(0)),
        }
    }

    fn update<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let result = change(&mut self.lock());
        self.changed.send_replace(());
        result
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
