use std::collections::{HashMap, VecDeque};
use std::sync::{Mutex, PoisonError};

use minecraft::instance::{InstanceError, LogLine, RunningMarker};
use tauri::{AppHandle, Emitter};
use tokio::sync::{broadcast, oneshot};
use uuid::Uuid;

use super::events::{ProcessEvent, STATUS_EVENT};
use super::status::{InstanceStatus, StatusEvent};

const LOG_CAPACITY: usize = 10_000;
const EVENT_CAPACITY: usize = 16;

#[derive(Default)]
struct Entry {
    status: Option<InstanceStatus>,
    stop: Option<oneshot::Sender<()>>,
    logs: VecDeque<LogLine>,
    detached: bool,
}

pub struct Processes {
    entries: Mutex<HashMap<Uuid, Entry>>,
    events: broadcast::Sender<ProcessEvent>,
}

impl Default for Processes {
    fn default() -> Self {
        Self {
            entries: Mutex::new(HashMap::new()),
            events: broadcast::channel(EVENT_CAPACITY).0,
        }
    }
}

impl Processes {
    pub fn any_active(&self) -> bool {
        self.lock()
            .values()
            .any(|entry| entry.status.as_ref().is_some_and(InstanceStatus::is_active))
    }

    pub fn is_active(&self, id: Uuid) -> bool {
        self.lock()
            .get(&id)
            .and_then(|entry| entry.status.as_ref())
            .is_some_and(InstanceStatus::is_active)
    }

    pub fn statuses(&self) -> Vec<StatusEvent> {
        self.lock()
            .iter()
            .filter_map(|(id, entry)| {
                entry
                    .status
                    .clone()
                    .map(|status| StatusEvent { id: *id, status })
            })
            .collect()
    }

    pub fn logs(&self, id: Uuid) -> Vec<LogLine> {
        self.lock()
            .get(&id)
            .map_or_else(Vec::new, |entry| entry.logs.iter().cloned().collect())
    }

    pub fn dismiss(&self, app: &AppHandle, id: Uuid) {
        let dismissed = {
            let mut entries = self.lock();
            match entries.get_mut(&id) {
                Some(entry)
                    if entry
                        .status
                        .as_ref()
                        .is_some_and(InstanceStatus::is_settled) =>
                {
                    entry.status = None;
                    true
                }
                _ => false,
            }
        };
        if dismissed {
            emit(app, id, InstanceStatus::Idle);
        }
    }

    pub(super) fn begin(
        &self,
        app: &AppHandle,
        id: Uuid,
        clear_logs: bool,
    ) -> Result<(), InstanceError> {
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            if entry.status.as_ref().is_some_and(InstanceStatus::is_active) {
                return Err(InstanceError::Running(id));
            }
            entry.status = Some(InstanceStatus::Resolving);
            entry.stop = None;
            entry.detached = false;
            if clear_logs {
                entry.logs.clear();
            }
        }
        emit(app, id, InstanceStatus::Resolving);
        Ok(())
    }

    pub(super) fn set(&self, app: &AppHandle, id: Uuid, status: InstanceStatus) {
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            if !status.is_active() {
                entry.stop = None;
                entry.detached = false;
            }
            entry.status = match status {
                InstanceStatus::Idle => None,
                ref status => Some(status.clone()),
            };
        }
        if let InstanceStatus::Exited { code } = status {
            let _ = self.events.send(ProcessEvent::Exited { id, code });
        }
        emit(app, id, status);
    }

    pub(super) fn started(
        &self,
        app: &AppHandle,
        id: Uuid,
        status: InstanceStatus,
        stop: oneshot::Sender<()>,
    ) {
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            entry.status = Some(status.clone());
            entry.stop = Some(stop);
        }
        let _ = self.events.send(ProcessEvent::Started { id });
        emit(app, id, status);
    }

    pub(super) fn detached(&self, app: &AppHandle, id: Uuid, marker: &RunningMarker) {
        let status = InstanceStatus::Running {
            pid: Some(marker.pid),
            offline: false,
            warnings: Vec::new(),
        };
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            if entry.status.as_ref().is_some_and(InstanceStatus::is_active) {
                return;
            }
            entry.status = Some(status.clone());
            entry.detached = true;
        }
        emit(app, id, status);
    }

    pub(super) fn is_detached(&self, id: Uuid) -> bool {
        self.lock().get(&id).is_some_and(|entry| entry.detached)
    }

    pub(super) fn take_stop(&self, id: Uuid) -> Option<oneshot::Sender<()>> {
        self.lock().get_mut(&id).and_then(|entry| entry.stop.take())
    }

    pub(super) fn push_log(&self, id: Uuid, line: LogLine) {
        let mut entries = self.lock();
        let logs = &mut entries.entry(id).or_default().logs;
        if logs.len() == LOG_CAPACITY {
            logs.pop_front();
        }
        logs.push_back(line);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<Uuid, Entry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn emit(app: &AppHandle, id: Uuid, status: InstanceStatus) {
    let _ = app.emit(STATUS_EVENT, StatusEvent { id, status });
}
