use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tokio::task::JoinHandle;

use super::Stage;

const INTERVAL: Duration = Duration::from_millis(100);

#[derive(Clone, Default)]
pub(crate) struct Counter {
    done: Arc<AtomicU64>,
    total: Arc<AtomicU64>,
}

impl Counter {
    pub(crate) fn add(&self, bytes: u64) {
        self.done.fetch_add(bytes, Ordering::Relaxed);
    }

    pub(crate) fn set_total(&self, total: u64) {
        self.total.store(total, Ordering::Relaxed);
    }

    pub(crate) async fn watch<T>(
        &self,
        mut task: JoinHandle<io::Result<T>>,
        stage: impl Fn(u64, u64) -> Stage,
        mut on_stage: impl FnMut(Stage),
    ) -> io::Result<T> {
        let mut ticker = tokio::time::interval(INTERVAL);
        let result = loop {
            tokio::select! {
                result = &mut task => break result,
                _ = ticker.tick() => on_stage(stage(
                    self.done.load(Ordering::Relaxed),
                    self.total.load(Ordering::Relaxed),
                )),
            }
        };
        result.unwrap_or_else(|error| std::panic::resume_unwind(error.into_panic()))
    }
}
