use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

#[derive(Default)]
pub(in crate::runtime) struct Pause {
    clock: Mutex<Clock>,
}

#[derive(Default)]
struct Clock {
    since: Option<Instant>,
    total: Duration,
}

pub(in crate::runtime) struct Waiting {
    pause: Arc<Pause>,
}

impl Pause {
    pub fn wait(self: &Arc<Self>) -> Waiting {
        self.clock().since = Some(Instant::now());
        Waiting {
            pause: self.clone(),
        }
    }

    pub fn paused(&self) -> Duration {
        let clock = self.clock();
        clock.total + clock.since.map_or(Duration::ZERO, |since| since.elapsed())
    }

    fn clock(&self) -> std::sync::MutexGuard<'_, Clock> {
        self.clock.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        let mut clock = self.pause.clock();
        if let Some(since) = clock.since.take() {
            clock.total += since.elapsed();
        }
    }
}
