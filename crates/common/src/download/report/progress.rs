use serde::Serialize;

use super::Event;
use crate::download::Job;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Progress {
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub done_files: usize,
    pub total_files: usize,
}

impl Progress {
    pub(in crate::download) fn new(jobs: &[Job]) -> Self {
        Self {
            done_bytes: 0,
            total_bytes: jobs.iter().filter_map(|job| job.size).sum(),
            done_files: 0,
            total_files: jobs.len(),
        }
    }

    pub(in crate::download) fn apply(&mut self, event: Event) {
        match event {
            Event::Total(bytes) => self.total_bytes += bytes,
            Event::Bytes(bytes) => self.done_bytes += bytes,
            Event::Rewind(bytes) => self.done_bytes = self.done_bytes.saturating_sub(bytes),
            Event::File => self.done_files += 1,
        }
    }
}
