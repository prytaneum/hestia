use std::sync::{Arc, PoisonError};
use std::time::Duration;

use chrono::{DateTime, SubsecRound, TimeDelta, Utc};
use common::error::ErrorPayload;
use common::text::label;
use db::Repository;
use db::daemon::TaskRecord;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::run::MAX_COMMAND_CHARS;
use super::stored::{decode, encode};
use super::{BackupKind, Schedule, ServerError, ServerEvent, ServerManager, ServerStatus};

const POLL: Duration = Duration::from_secs(30);
const RETRY: Duration = Duration::from_secs(5);
const MISSED: TimeDelta = TimeDelta::minutes(5);
const PATIENCE: Duration = Duration::from_secs(30 * 60);
const REMINDERS: [TimeDelta; 2] = [TimeDelta::minutes(1), TimeDelta::seconds(10)];
const MAX_WARNING: TimeDelta = TimeDelta::days(1);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Backup { keep: u32 },
    Restart { warn_minutes: u32 },
    Stop { warn_minutes: u32 },
    Start,
    Command { command: String },
}

#[derive(Debug, Clone)]
pub struct Task {
    pub id: Uuid,
    pub server_id: Uuid,
    pub action: Action,
    pub schedule: Schedule,
    pub enabled: bool,
    pub running: bool,
    pub next: Option<DateTime<Utc>>,
    pub last: Option<TaskRun>,
}

#[derive(Debug, Clone)]
pub struct TaskRun {
    pub at: DateTime<Utc>,
    pub error: Option<ErrorPayload>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskUpdate {
    pub action: Option<Action>,
    pub schedule: Option<Schedule>,
    pub enabled: Option<bool>,
}

enum Outcome {
    Ran,
    Skipped(&'static str),
}

impl Task {
    fn is_still(&self, planned: &Self) -> bool {
        self.enabled && self.schedule == planned.schedule
    }
}

impl Action {
    fn validated(self) -> Result<Self, ServerError> {
        match self {
            Self::Command { command } => label(&command, MAX_COMMAND_CHARS)
                .map(|command| Self::Command { command })
                .ok_or(ServerError::InvalidCommand),
            Self::Backup { keep: 0 } => Err(ServerError::InvalidSchedule(
                "keep at least one backup".to_owned(),
            )),
            action if action.warning() > MAX_WARNING => Err(ServerError::InvalidSchedule(
                "players can be warned at most a day ahead".to_owned(),
            )),
            action => Ok(action),
        }
    }

    fn warning(&self) -> TimeDelta {
        match self {
            Self::Restart { warn_minutes } | Self::Stop { warn_minutes } => {
                TimeDelta::minutes(i64::from(*warn_minutes))
            }
            Self::Backup { .. } | Self::Start | Self::Command { .. } => TimeDelta::zero(),
        }
    }
}

impl ServerManager {
    pub async fn tasks(&self, server: &str) -> Result<Vec<Task>, ServerError> {
        let record = self.find(server).await?;
        self.db
            .tasks()
            .of(&record.id)
            .await?
            .into_iter()
            .map(|task| self.task(task))
            .collect()
    }

    #[tracing::instrument(skip(self))]
    pub async fn create_task(
        &self,
        server: &str,
        action: Action,
        schedule: Schedule,
    ) -> Result<Task, ServerError> {
        let server_id = self.find(server).await?.id;
        let action = action.validated()?;
        schedule.validate()?;
        let now = Utc::now();
        let record = TaskRecord {
            id: Uuid::new_v4(),
            server_id,
            action: encode(&action)?,
            schedule: encode(&schedule)?,
            enabled: true,
            next_at: schedule.next(now),
            last_at: None,
            last_error: None,
            created_at: now,
        };
        self.db.tasks().insert(&record).await?;
        self.task_changed(server_id);
        self.task(record)
    }

    #[tracing::instrument(skip(self))]
    pub async fn update_task(&self, task: &str, update: TaskUpdate) -> Result<Task, ServerError> {
        let mut record = self.find_task(task).await?;
        if let Some(action) = update.action {
            record.action = encode(&action.validated()?)?;
        }
        let planned = (record.schedule.clone(), record.enabled);
        if let Some(schedule) = update.schedule {
            schedule.validate()?;
            record.schedule = encode(&schedule)?;
        }
        if let Some(enabled) = update.enabled {
            record.enabled = enabled;
        }
        if planned != (record.schedule.clone(), record.enabled) {
            let schedule: Schedule = decode(&record.schedule)?;
            record.next_at = schedule.next(Utc::now()).filter(|_| record.enabled);
        }
        self.db.tasks().update(&record).await?;
        self.task_changed(record.server_id);
        self.task(record)
    }

    #[tracing::instrument(skip(self))]
    pub async fn remove_task(&self, task: &str) -> Result<(), ServerError> {
        let record = self.find_task(task).await?;
        self.db.tasks().delete(&record.id).await?;
        self.task_changed(record.server_id);
        Ok(())
    }

    pub(super) async fn copy_tasks(&self, from: Uuid, to: Uuid) -> Result<(), ServerError> {
        for task in self.db.tasks().of(&from).await? {
            let now = Utc::now();
            let schedule: Schedule = decode(&task.schedule)?;
            self.db
                .tasks()
                .insert(&TaskRecord {
                    id: Uuid::new_v4(),
                    server_id: to,
                    next_at: schedule.next(now).filter(|_| task.enabled),
                    last_at: None,
                    last_error: None,
                    created_at: now,
                    ..task
                })
                .await?;
        }
        self.task_changed(to);
        Ok(())
    }

    #[tracing::instrument(skip(self))]
    pub async fn run_task(self: &Arc<Self>, task: &str) -> Result<(), ServerError> {
        let task = self.task(self.find_task(task).await?)?;
        if !self.begin_task(&task) {
            return Err(ServerError::Busy);
        }
        let manager = self.clone();
        tokio::spawn(async move {
            manager.perform(&task, true).await;
            manager.end_task(&task);
        });
        Ok(())
    }

    pub async fn run_schedule(self: Arc<Self>) {
        let mut changed = self.tasks_changed.subscribe();
        while !self.is_closing() {
            let wait = match self.fire_due().await {
                Ok(wait) => wait,
                Err(error) => {
                    tracing::error!(%error, "cannot read the scheduled tasks");
                    RETRY
                }
            };
            tokio::select! {
                () = tokio::time::sleep(wait) => {}
                _ = changed.changed() => {}
            }
        }
    }

    async fn fire_due(self: &Arc<Self>) -> Result<Duration, ServerError> {
        let mut wait = POLL;
        for record in self.db.tasks().planned().await? {
            let Some(due) = record.next_at else {
                continue;
            };
            let task = match self.task(record) {
                Ok(task) => task,
                Err(error) => {
                    tracing::warn!(%error, "ignoring a scheduled task");
                    continue;
                }
            };
            let now = Utc::now();
            let start = due - task.action.warning();
            if start > now {
                wait = wait.min((start - now).to_std().unwrap_or_default());
                continue;
            }
            let next = task.schedule.next(due.max(now));
            self.db.tasks().set_next(&task.id, next).await?;
            wait = Duration::ZERO;
            let missed = now - due > MISSED && !matches!(task.action, Action::Backup { .. });
            if missed || !self.begin_task(&task) {
                tracing::info!(id = %task.id, %due, missed, "scheduled task skipped");
                self.emit(ServerEvent::Tasks { id: task.server_id });
                continue;
            }
            let manager = self.clone();
            tokio::spawn(async move {
                let planned = manager.warn(&task, due).await;
                if planned {
                    manager.perform(&task, false).await;
                }
                manager.end_task(&task);
                if !planned && let Err(error) = manager.replan(&task).await {
                    tracing::error!(id = %task.id, %error, "cannot plan the scheduled task again");
                }
            });
        }
        Ok(wait)
    }

    async fn warn(&self, task: &Task, due: DateTime<Utc>) -> bool {
        let mut changed = self.tasks_changed.subscribe();
        let left = due - Utc::now().round_subsecs(0);
        let marks = std::iter::once(left)
            .chain(REMINDERS.into_iter().filter(|mark| *mark < left))
            .filter(|mark| *mark > TimeDelta::zero())
            .chain(std::iter::once(TimeDelta::zero()));
        for mark in marks {
            let current = loop {
                let Some(current) = self.current(task).await.filter(|now| now.is_still(task))
                else {
                    return false;
                };
                tokio::select! {
                    () = sleep_until(due - mark) => break current,
                    _ = changed.changed() => {}
                }
            };
            if mark > TimeDelta::zero() {
                self.announce(&current, mark).await;
            }
        }
        true
    }

    async fn replan(&self, task: &Task) -> Result<(), ServerError> {
        if let Some(current) = self.current(task).await.filter(|current| current.enabled) {
            let next = current.schedule.next(Utc::now());
            self.db.tasks().set_next(&current.id, next).await?;
            self.task_changed(current.server_id);
        }
        Ok(())
    }

    async fn announce(&self, task: &Task, left: TimeDelta) {
        let verb = match task.action {
            Action::Restart { .. } => "restarts",
            Action::Stop { .. } => "stops",
            Action::Backup { .. } | Action::Start | Action::Command { .. } => return,
        };
        let session = self.session(task.server_id);
        if session.status() != ServerStatus::Running {
            return;
        }
        if let Ok(record) = self.record(task.server_id).await
            && let Ok(provider) = self.providers.get(&record.software)
        {
            let announce = provider.profile().commands.announce;
            let _ = session.command(format!(
                "{announce} The server {verb} in {}",
                duration(left)
            ));
        }
    }

    async fn perform(self: &Arc<Self>, task: &Task, forced: bool) {
        let server = task.server_id;
        let _turn = self.turns.acquire(&server).await;
        let session = self.session(server);
        let _ = tokio::time::timeout(PATIENCE, session.calm()).await;
        let Some(task) = self
            .current(task)
            .await
            .filter(|current| forced || current.is_still(task))
        else {
            return;
        };
        let error = match self.act(&task, forced).await {
            Ok(Outcome::Ran) => None,
            Ok(Outcome::Skipped(reason)) => {
                tracing::info!(id = %task.id, reason, "scheduled task skipped");
                if forced {
                    session.note(format!("Scheduled task skipped: {reason}"));
                }
                return;
            }
            Err(_) if self.is_closing() => return,
            Err(error) => {
                tracing::warn!(id = %task.id, detail = %error.detail, "scheduled task failed");
                session.note(format!("Scheduled task failed: {}", error.detail));
                Some(error)
            }
        };
        if let Err(error) = self.db.tasks().set_last(&task.id, Utc::now(), error).await {
            tracing::error!(id = %task.id, %error, "cannot record the scheduled task's run");
        }
    }

    async fn act(self: &Arc<Self>, task: &Task, forced: bool) -> Result<Outcome, ErrorPayload> {
        let id = task.server_id;
        let session = self.session(id);
        let status = session.status();
        let running = status == ServerStatus::Running;
        match &task.action {
            Action::Backup { keep } => {
                if !forced && !status.is_active() && self.is_backed_up(id).await? {
                    return Ok(Outcome::Skipped("nothing changed since the last backup"));
                }
                let record = self.record(id).await?;
                let kind = BackupKind::Automatic;
                self.create_backup(record, kind, Some(task.id)).await?;
                self.prune(id, task.id, *keep).await?;
            }
            Action::Restart { .. } if running => {
                self.restart(&id.to_string()).await?;
                self.settled_start(id).await?;
            }
            Action::Stop { .. } if running => {
                self.stop(&id.to_string()).await?;
                session.settled().await;
            }
            Action::Command { command } if running => {
                self.command(&id.to_string(), command).await?;
            }
            Action::Start if !status.is_active() => {
                self.launch(id).await?;
                self.settled_start(id).await?;
            }
            Action::Start => return Ok(Outcome::Skipped("the server is already running")),
            Action::Restart { .. } | Action::Stop { .. } | Action::Command { .. } => {
                return Ok(Outcome::Skipped("the server is not running"));
            }
        }
        Ok(Outcome::Ran)
    }

    async fn settled_start(&self, id: Uuid) -> Result<(), ErrorPayload> {
        let session = self.session(id);
        let _ = tokio::time::timeout(PATIENCE, session.calm()).await;
        match session.status() {
            ServerStatus::Failed { error } => Err(error),
            _ => Ok(()),
        }
    }

    fn begin_task(&self, task: &Task) -> bool {
        let begun = self
            .running_tasks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(task.id);
        self.emit(ServerEvent::Tasks { id: task.server_id });
        begun
    }

    fn end_task(&self, task: &Task) {
        self.running_tasks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&task.id);
        self.emit(ServerEvent::Tasks { id: task.server_id });
    }

    fn task_changed(&self, server: Uuid) {
        self.tasks_changed.send_replace(());
        self.emit(ServerEvent::Tasks { id: server });
    }

    async fn current(&self, task: &Task) -> Option<Task> {
        let record = self.db.tasks().get(&task.id).await.ok()??;
        self.task(record).ok()
    }

    async fn find_task(&self, task: &str) -> Result<TaskRecord, ServerError> {
        let unknown = || ServerError::UnknownTask(task.to_owned());
        let id: Uuid = task.parse().map_err(|_| unknown())?;
        self.db.tasks().get(&id).await?.ok_or_else(unknown)
    }

    fn task(&self, record: TaskRecord) -> Result<Task, ServerError> {
        let running = self
            .running_tasks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(&record.id);
        Ok(Task {
            running,
            id: record.id,
            server_id: record.server_id,
            action: decode(&record.action)?,
            schedule: decode(&record.schedule)?,
            enabled: record.enabled,
            next: record.next_at,
            last: record.last_at.map(|at| TaskRun {
                at,
                error: record.last_error.map(|error| error.0),
            }),
        })
    }
}

async fn sleep_until(at: DateTime<Utc>) {
    if let Ok(left) = (at - Utc::now()).to_std() {
        tokio::time::sleep(left).await;
    }
}

fn duration(left: TimeDelta) -> String {
    let seconds = left.num_seconds();
    let (count, unit) = if seconds < 60 {
        (seconds, "second")
    } else {
        ((seconds + 30) / 60, "minute")
    };
    let plural = if count == 1 { "" } else { "s" };
    format!("{count} {unit}{plural}")
}
