//! The bytes written against one planned total, across all the files of a job.

use std::sync::atomic::{AtomicU64, Ordering};

use proto::minecraft::ProvisionProgress;

/// Bytes written so far against the planned total. It only moves forward and
/// is stamped on every event of the launch, so a phase with no bytes of its
/// own leaves it where it was.
pub struct Tally {
    total: u64,
    done: AtomicU64,
}

impl Tally {
    pub fn new(total: u64) -> Self {
        Tally {
            total,
            done: AtomicU64::new(0),
        }
    }

    pub fn stamp(&self, progress: &mut ProvisionProgress) {
        progress.overall_total = self.total;
        progress.overall_current = self.done.load(Ordering::Relaxed).min(self.total);
    }
}

/// One file's contribution to a [`Tally`]: fed the file's running byte count,
/// it adds only what is new.
pub struct Meter<'a> {
    tally: Option<&'a Tally>,
    seen: AtomicU64,
}

impl<'a> Meter<'a> {
    pub fn new(tally: Option<&'a Tally>) -> Self {
        Meter {
            tally,
            seen: AtomicU64::new(0),
        }
    }

    /// Record that `bytes` of this file are written; returns how many were new.
    pub fn reach(&self, bytes: u64) -> u64 {
        let delta = bytes.saturating_sub(self.seen.fetch_max(bytes, Ordering::Relaxed));
        if let Some(tally) = self.tally {
            tally.done.fetch_add(delta, Ordering::Relaxed);
        }
        delta
    }
}
