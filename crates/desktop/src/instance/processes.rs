use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use chrono::Utc;
use minecraft::instance::{InstanceError, Place};
use minecraft::process::{LogLine, RunningMarker, Usage};
use tauri::{AppHandle, Emitter};
use tokio::sync::{broadcast, oneshot};
use uuid::Uuid;

use super::events::{ProcessEvent, STATUS_EVENT};
use super::status::{InstanceStatus, StatusEvent};
use crate::ring::Ring;

const LOG_CAPACITY: usize = 10_000;
const USAGE_CAPACITY: usize = 120;
const EVENT_CAPACITY: usize = 16;

#[derive(Default)]
struct Entry {
    status: Option<InstanceStatus>,
    stop: Option<oneshot::Sender<()>>,
    logs: Ring<LogLine, LOG_CAPACITY>,
    usage: Ring<Usage, USAGE_CAPACITY>,
    detached: bool,
    held: bool,
}

impl Entry {
    fn is_busy(&self) -> bool {
        self.held || self.status.as_ref().is_some_and(InstanceStatus::is_active)
    }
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
    pub fn subscribe(&self) -> broadcast::Receiver<ProcessEvent> {
        self.events.subscribe()
    }

    pub fn is_running(&self, id: Uuid) -> bool {
        self.lock()
            .get(&id)
            .is_some_and(|entry| matches!(entry.status, Some(InstanceStatus::Running { .. })))
    }

    pub fn any_active(&self) -> bool {
        self.lock()
            .values()
            .any(|entry| entry.status.as_ref().is_some_and(InstanceStatus::is_active))
    }

    pub fn is_active(&self, id: Uuid) -> bool {
        self.lock().get(&id).is_some_and(Entry::is_busy)
    }

    pub(super) fn hold(&self, id: Uuid) -> Result<(), InstanceError> {
        let mut entries = self.lock();
        let entry = entries.entry(id).or_default();
        if entry.is_busy() {
            return Err(InstanceError::Running(id));
        }
        entry.held = true;
        Ok(())
    }

    pub(super) fn release(&self, id: Uuid) {
        if let Some(entry) = self.lock().get_mut(&id) {
            entry.held = false;
        }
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
            .map_or_else(Vec::new, |entry| entry.logs.to_vec())
    }

    pub fn usage(&self, id: Uuid) -> Vec<Usage> {
        self.lock()
            .get(&id)
            .map_or_else(Vec::new, |entry| entry.usage.to_vec())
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
        clear_history: bool,
    ) -> Result<(), InstanceError> {
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            if entry.is_busy() {
                return Err(InstanceError::Running(id));
            }
            entry.status = Some(InstanceStatus::Resolving);
            entry.stop = None;
            entry.detached = false;
            if clear_history {
                entry.logs.clear();
                entry.usage.clear();
            }
        }
        emit(app, id, InstanceStatus::Resolving);
        Ok(())
    }

    pub(super) fn set(&self, app: &AppHandle, id: Uuid, status: InstanceStatus) {
        let ended = {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            let was_running = matches!(entry.status, Some(InstanceStatus::Running { .. }));
            if !status.is_active() {
                entry.stop = None;
                entry.detached = false;
            }
            entry.status = match status {
                InstanceStatus::Idle => None,
                ref status => Some(status.clone()),
            };
            was_running && !matches!(status, InstanceStatus::Running { .. })
        };
        if ended {
            let _ = self.events.send(ProcessEvent::Ended);
        }
        emit(app, id, status);
    }

    pub(super) fn started(
        &self,
        app: &AppHandle,
        id: Uuid,
        status: InstanceStatus,
        detectable: bool,
        stop: oneshot::Sender<()>,
    ) {
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            entry.status = Some(status.clone());
            entry.stop = Some(stop);
        }
        let _ = self.events.send(ProcessEvent::Started {
            id,
            since: Utc::now(),
            detectable,
        });
        emit(app, id, status);
    }

    pub(super) fn detached(&self, app: &AppHandle, id: Uuid, marker: &RunningMarker) -> bool {
        let status = InstanceStatus::Running {
            pid: Some(marker.pid),
            offline: false,
            memory_max: marker.memory_max,
            warnings: Vec::new(),
        };
        {
            let mut entries = self.lock();
            let entry = entries.entry(id).or_default();
            if entry.status.as_ref().is_some_and(InstanceStatus::is_active) {
                return false;
            }
            entry.status = Some(status.clone());
            entry.detached = true;
        }
        let _ = self.events.send(ProcessEvent::Started {
            id,
            since: marker.started_at,
            detectable: marker.detectable,
        });
        emit(app, id, status);
        true
    }

    pub(super) fn is_detached(&self, id: Uuid) -> bool {
        self.lock().get(&id).is_some_and(|entry| entry.detached)
    }

    pub(super) fn take_stop(&self, id: Uuid) -> Option<oneshot::Sender<()>> {
        self.lock().get_mut(&id).and_then(|entry| entry.stop.take())
    }

    pub(super) fn moved(&self, id: Uuid, place: Place) {
        let _ = self.events.send(ProcessEvent::Moved { id, place });
    }

    pub(super) fn push_log(&self, id: Uuid, line: LogLine) {
        self.lock().entry(id).or_default().logs.push(line);
    }

    pub(super) fn push_usage(&self, id: Uuid, usage: Usage) {
        self.lock().entry(id).or_default().usage.push(usage);
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<Uuid, Entry>> {
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn emit(app: &AppHandle, id: Uuid, status: InstanceStatus) {
    let _ = app.emit(STATUS_EVENT, StatusEvent { id, status });
}
