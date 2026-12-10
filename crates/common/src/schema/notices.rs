//! The quarantines of this process, so a front-end can show them: the operation that trips
//! over one does not cause it, and the entry would otherwise just stop being listed. Global
//! because documents are loaded far below anything that could hold a sink.

use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Quarantine {
    pub document: String,
    /// Where it was set aside to, or where it still is if the rename failed.
    pub path: String,
    pub detail: String,
}

/// The oldest are dropped past this; the log keeps them all.
const LIMIT: usize = 64;

/// A position in the sink, still meaningful after old entries are dropped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mark(u64);

struct Sink {
    next: u64,
    entries: Vec<(u64, Quarantine)>,
}

fn sink() -> &'static Mutex<Sink> {
    static SINK: OnceLock<Mutex<Sink>> = OnceLock::new();
    SINK.get_or_init(|| {
        Mutex::new(Sink {
            next: 0,
            entries: Vec::new(),
        })
    })
}

pub fn record(quarantine: Quarantine) {
    let mut sink = sink().lock().unwrap();
    let seq = sink.next;
    sink.next += 1;
    sink.entries.push((seq, quarantine));
    if sink.entries.len() > LIMIT {
        sink.entries.remove(0);
    }
}

/// Paired with [`since`] around one operation.
pub fn mark() -> Mark {
    Mark(sink().lock().unwrap().next)
}

pub fn since(mark: Mark) -> Vec<Quarantine> {
    sink()
        .lock()
        .unwrap()
        .entries
        .iter()
        .filter(|(seq, _)| *seq >= mark.0)
        .map(|(_, quarantine)| quarantine.clone())
        .collect()
}

pub fn all() -> Vec<Quarantine> {
    since(Mark(0))
}
