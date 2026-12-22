use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::sync::watch;

use super::protocol::{Event, now};

const CAPACITY: usize = 5_000;

pub struct Journal {
    ready: Vec<String>,
    state: Mutex<State>,
    changed: watch::Sender<()>,
}

#[derive(Default)]
struct State {
    events: VecDeque<Event>,
    next: usize,
    next_at: u64,
    ready: bool,
    exit: Option<Option<i32>>,
}

pub struct Batch {
    pub ready: bool,
    pub events: Vec<Event>,
    pub exit: Option<Option<i32>>,
    pub next: usize,
}

impl Journal {
    pub fn new(ready: Vec<String>) -> Self {
        Self {
            ready,
            state: Mutex::default(),
            changed: watch::Sender::new(()),
        }
    }

    pub fn output(&self, text: String) {
        self.update(|state| {
            state.ready |= self.ready.iter().all(|part| text.contains(part));
            let at = state.stamp(now());
            state.push(Event::Output { at, text });
        });
    }

    pub fn input(&self, at: u64, text: String) {
        self.update(|state| {
            let at = state.stamp(at);
            state.push(Event::Input { at, text });
        });
    }

    pub fn exited(&self, code: Option<i32>) {
        self.update(|state| state.exit = Some(code));
    }

    pub fn watch(&self) -> watch::Receiver<()> {
        self.changed.subscribe()
    }

    pub fn after(&self, cursor: usize) -> Batch {
        let state = self.lock();
        let first = state.next - state.events.len();
        Batch {
            ready: state.ready,
            events: state
                .events
                .iter()
                .skip(cursor.saturating_sub(first))
                .cloned()
                .collect(),
            exit: state.exit,
            next: state.next,
        }
    }

    fn update(&self, change: impl FnOnce(&mut State)) {
        change(&mut self.lock());
        self.changed.send_replace(());
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl State {
    fn stamp(&mut self, at: u64) -> u64 {
        let at = at.max(self.next_at);
        self.next_at = at + 1;
        at
    }

    fn push(&mut self, event: Event) {
        if self.events.len() == CAPACITY {
            self.events.pop_front();
        }
        self.events.push_back(event);
        self.next += 1;
    }
}
