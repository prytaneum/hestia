use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

pub(super) const BURST: f64 = 30.0;
pub(super) const REFILL_PER_SECOND: f64 = 1.0;

/// A token bucket for each plugin.
pub(in crate::runtime) struct Buckets {
    burst: f64,
    refill_per_second: f64,
    buckets: Mutex<HashMap<String, (f64, Instant)>>,
}

impl Default for Buckets {
    fn default() -> Self {
        Buckets::new(BURST, REFILL_PER_SECOND)
    }
}

impl Buckets {
    pub fn new(burst: f64, refill_per_second: f64) -> Self {
        Buckets {
            burst,
            refill_per_second,
            buckets: Mutex::default(),
        }
    }

    pub fn spend(&self, plugin: &str) -> bool {
        self.take(plugin).is_ok()
    }

    pub fn take(&self, plugin: &str) -> Result<(), Duration> {
        let now = Instant::now();
        let mut buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        let (tokens, last) = buckets
            .entry(plugin.to_owned())
            .or_insert((self.burst, now));
        let refilled = *tokens + now.duration_since(*last).as_secs_f64() * self.refill_per_second;
        *tokens = refilled.min(self.burst);
        *last = now;
        match *tokens >= 1.0 {
            true => {
                *tokens -= 1.0;
                Ok(())
            }
            false => Err(Duration::from_secs_f64(
                (1.0 - *tokens) / self.refill_per_second,
            )),
        }
    }
}
