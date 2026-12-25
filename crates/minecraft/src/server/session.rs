use std::collections::{HashMap, VecDeque};
use std::mem::discriminant;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, mpsc, oneshot, watch};
use uuid::Uuid;

use super::shim::{CommandOutcome, Online, Request, now};
use super::{
    LogLine, LogMark, LogQuery, LogSource, Logs, ServerError, ServerEvent, ServerStatus, Stage,
    Suggestions,
};
use crate::process::RunningMarker;

const LOG_CAPACITY: usize = 5_000;
const LOG_WAIT: Duration = Duration::from_secs(20);
const LOG_BATCH: Duration = Duration::from_millis(50);
const STAGE_INTERVAL: Duration = Duration::from_millis(100);

pub(super) struct Session {
    id: Uuid,
    events: broadcast::Sender<ServerEvent>,
    state: Mutex<State>,
    changed: watch::Sender<()>,
}

#[derive(Default)]
struct State {
    status: ServerStatus,
    staged: Option<Instant>,
    busy: bool,
    copying: bool,
    lines: VecDeque<LogLine>,
    next: u64,
    suspended: bool,
    restart: bool,
    stop: Option<String>,
    process: Option<RunningMarker>,
    online: Option<Online>,
    run: Option<mpsc::UnboundedSender<Request>>,
    completions: HashMap<u64, oneshot::Sender<Suggestions>>,
    last_completion: u64,
    confirmations: HashMap<u64, oneshot::Sender<CommandOutcome>>,
}

pub(super) type Requests = mpsc::UnboundedReceiver<Request>;

pub(super) struct Hold(Arc<Session>);

impl Drop for Hold {
    fn drop(&mut self) {
        self.0.update(|state| state.busy = false);
    }
}

pub(super) struct Copying {
    session: Arc<Session>,
    live: bool,
    process: Option<RunningMarker>,
}

impl Copying {
    pub(super) fn session(&self) -> &Arc<Session> {
        &self.session
    }

    pub(super) fn is_live(&self) -> bool {
        self.live
    }

    pub(super) fn is_interrupted(&self) -> bool {
        let state = self.session.lock();
        self.live && (state.status != ServerStatus::Running || state.process != self.process)
    }

    pub(super) fn replace(self) -> Result<Requests, ServerError> {
        self.session.update(|state| {
            state.copying = false;
            let requests = state.begin()?;
            state.busy = true;
            Ok(requests)
        })
    }
}

impl Drop for Copying {
    fn drop(&mut self) {
        self.session.update(|state| state.copying = false);
    }
}

impl State {
    fn idle(&self) -> Result<(), ServerError> {
        if self.busy || self.copying {
            return Err(ServerError::Busy);
        }
        if self.status.is_active() {
            return Err(ServerError::Running);
        }
        Ok(())
    }

    fn begin(&mut self) -> Result<Requests, ServerError> {
        self.idle()?;
        let (sender, requests) = mpsc::unbounded_channel();
        self.status = ServerStatus::Resolving;
        self.staged = None;
        self.suspended = false;
        self.restart = false;
        self.run = Some(sender);
        Ok(requests)
    }

    fn push(&mut self, at: u64, source: LogSource, text: String) -> u64 {
        self.append(at, source, text, None)
    }

    fn append(&mut self, at: u64, source: LogSource, text: String, mark: Option<LogMark>) -> u64 {
        let position = at.max(self.next);
        if self.lines.len() == LOG_CAPACITY {
            self.lines.pop_front();
        }
        self.lines.push_back(LogLine {
            position,
            source,
            text,
            mark,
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

impl Session {
    pub(super) fn new(id: Uuid, events: broadcast::Sender<ServerEvent>) -> Self {
        Self {
            id,
            events,
            state: Mutex::default(),
            changed: watch::Sender::new(()),
        }
    }

    pub(super) fn status(&self) -> ServerStatus {
        self.lock().status.clone()
    }

    pub(super) fn process(&self) -> Option<RunningMarker> {
        self.lock().process.clone()
    }

    pub(super) fn begin(self: &Arc<Self>) -> Result<Requests, ServerError> {
        self.update(State::begin)
    }

    pub(super) fn install(self: &Arc<Self>) -> Result<Requests, ServerError> {
        self.update(|state| {
            let requests = state.begin()?;
            state.busy = true;
            Ok(requests)
        })
    }

    pub(super) fn hold(self: &Arc<Self>) -> Result<Hold, ServerError> {
        let mut state = self.lock();
        state.idle()?;
        state.busy = true;
        Ok(Hold(self.clone()))
    }

    pub(super) fn copy(self: &Arc<Self>) -> Result<Copying, ServerError> {
        let mut state = self.lock();
        let live = state.status == ServerStatus::Running;
        if state.busy || state.copying || (!live && state.status.is_active()) {
            return Err(ServerError::Busy);
        }
        state.copying = true;
        Ok(Copying {
            session: self.clone(),
            live,
            process: state.process.clone(),
        })
    }

    pub(super) fn replay(&self) {
        self.update(|state| {
            state.lines.clear();
            state.next = 0;
        });
    }

    pub(super) fn stage(&self, stage: Stage) {
        let status = ServerStatus::from(stage);
        {
            let state = self.lock();
            let repeated = discriminant(&state.status) == discriminant(&status);
            let recent = state.staged.is_some_and(|at| at.elapsed() < STAGE_INTERVAL);
            if !state.status.is_preparing() || (repeated && recent) {
                return;
            }
        }
        self.update(|state| {
            if state.status.is_preparing() {
                state.staged = Some(Instant::now());
                state.status = status;
            }
        });
    }

    pub(super) fn launched(&self, stop: String, process: Option<RunningMarker>) {
        self.update(|state| {
            state.process = process;
            state.stop = Some(stop);
            if state.status.is_preparing() {
                state.status = ServerStatus::Starting;
            }
        });
    }

    pub(super) fn exited(&self) {
        self.update(|state| {
            state.process = None;
            state.online = None;
        });
    }

    pub(super) fn online(&self) -> Option<Online> {
        self.lock().online.clone()
    }

    pub(super) fn follow_players(&self, online: Online) {
        self.update(|state| state.online = Some(online));
        let _ = self.events.send(ServerEvent::Players { id: self.id });
    }

    pub(super) async fn gone(&self, player: &str) {
        self.until(|state| {
            state
                .online
                .as_ref()
                .is_none_or(|online| !online.contains_key(player))
        })
        .await;
    }

    pub(super) fn recover(&self, note: String) -> bool {
        self.update(|state| {
            let crashed = state.status == ServerStatus::Running;
            if crashed {
                state.status = ServerStatus::Resolving;
                state.push(now(), LogSource::Hestia, note);
            }
            crashed
        })
    }

    pub(super) fn restart(&self) -> Result<bool, ServerError> {
        let active = self.update(|state| {
            if state.busy {
                return Err(ServerError::Busy);
            }
            state.restart = state.status.is_active();
            Ok(state.restart)
        })?;
        if active {
            let _ = self.halt();
        }
        Ok(active)
    }

    pub(super) fn restarting(&self) -> bool {
        self.update(|state| {
            let restart = std::mem::take(&mut state.restart);
            if restart {
                state.status = ServerStatus::Resolving;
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
            state.busy = false;
            state.run = None;
            state.completions.clear();
            state.confirmations.clear();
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

    pub(super) fn output(&self, at: u64, text: String, mark: Option<LogMark>) {
        self.update(|state| state.append(at, LogSource::Server, text, mark));
    }

    pub(super) fn replayed(&self, at: u64, command: String) {
        self.update(|state| state.command(at, command));
    }

    pub(super) fn command(&self, command: String) -> Result<u64, ServerError> {
        self.input(command, None)
    }

    pub(super) async fn execute(
        &self,
        command: String,
        confirms: impl Fn(&str) -> bool,
    ) -> Result<CommandOutcome, ServerError> {
        let (sender, outcome) = oneshot::channel();
        let after = self.input(command, Some(sender))?;
        match outcome.await.map_err(|_| ServerError::NotRunning)? {
            CommandOutcome::Unsupported => {
                self.prints(after, confirms).await;
                Ok(CommandOutcome::Done)
            }
            outcome => Ok(outcome),
        }
    }

    pub(super) fn ran(&self, at: u64, outcome: CommandOutcome) {
        if let Some(pending) = self.lock().confirmations.remove(&at) {
            let _ = pending.send(outcome);
        }
    }

    fn input(
        &self,
        command: String,
        confirmation: Option<oneshot::Sender<CommandOutcome>>,
    ) -> Result<u64, ServerError> {
        self.update(|state| {
            let (ServerStatus::Starting | ServerStatus::Running, Some(run)) =
                (&state.status, &state.run)
            else {
                return Err(ServerError::NotRunning);
            };
            let run = run.clone();
            let at = state.command(now(), command.clone());
            let confirm = confirmation.is_some();
            state
                .confirmations
                .retain(|_, pending| !pending.is_closed());
            state
                .confirmations
                .extend(confirmation.map(|sender| (at, sender)));
            let _ = run.send(Request::Input {
                at,
                text: command,
                confirm,
            });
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
        self.until(|state| !state.status.is_active()).await;
    }

    pub(super) async fn calm(&self) {
        self.until(|state| {
            !state.busy
                && !state.copying
                && (state.status == ServerStatus::Running || !state.status.is_active())
        })
        .await;
    }

    pub(super) async fn copied(&self) {
        self.until(|state| !state.copying).await;
    }

    async fn until(&self, reached: impl Fn(&State) -> bool) {
        let mut changed = self.changed.subscribe();
        while !reached(&self.lock()) {
            let _ = changed.changed().await;
        }
    }

    async fn prints(&self, mut after: u64, expected: impl Fn(&str) -> bool) {
        loop {
            let logs = self
                .logs(LogQuery {
                    after: Some(after),
                    tail: None,
                    wait: true,
                })
                .await;
            let printed = logs
                .lines
                .iter()
                .any(|line| line.source == LogSource::Server && expected(&line.text));
            if printed || logs.status != ServerStatus::Running {
                return;
            }
            after = logs.next;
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
        let mut state = self.lock();
        let before = state.status.clone();
        let result = change(&mut state);
        if state.status != before {
            let _ = self.events.send(ServerEvent::Status {
                id: self.id,
                status: state.status.clone(),
            });
        }
        drop(state);
        self.changed.send_replace(());
        result
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
