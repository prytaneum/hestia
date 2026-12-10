use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::{sleep_until, timeout_at, Instant};

use super::buckets::Buckets;

const SHORT_CALLS: usize = 8;
const LONG_CALLS: usize = 2;
const CALLS_PER_SECOND: f64 = 50.0;

struct Pools {
    short: Arc<Semaphore>,
    long: Arc<Semaphore>,
}

impl Pools {
    fn of(&self, long: bool) -> Arc<Semaphore> {
        if long { &self.long } else { &self.short }.clone()
    }
}

/// The slots and call rate of each plugin's UI module.
pub(in crate::runtime) struct UiCalls {
    rate: Buckets,
    pools: Mutex<HashMap<String, Arc<Pools>>>,
}

impl Default for UiCalls {
    fn default() -> Self {
        UiCalls {
            rate: Buckets::new(CALLS_PER_SECOND, CALLS_PER_SECOND),
            pools: Mutex::default(),
        }
    }
}

impl UiCalls {
    fn pools(&self, plugin: &str) -> Arc<Pools> {
        self.pools
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(plugin.to_owned())
            .or_insert_with(|| {
                Arc::new(Pools {
                    short: Arc::new(Semaphore::new(SHORT_CALLS)),
                    long: Arc::new(Semaphore::new(LONG_CALLS)),
                })
            })
            .clone()
    }

    pub fn spend(&self, plugin: &str) -> bool {
        self.rate.spend(plugin)
    }

    pub fn admit(&self, plugin: &str, long: bool) -> Option<OwnedSemaphorePermit> {
        let slot = self.pools(plugin).of(long).try_acquire_owned().ok()?;
        self.rate.spend(plugin).then_some(slot)
    }

    pub async fn wait(
        &self,
        plugin: &str,
        long: bool,
        deadline: Instant,
    ) -> Option<OwnedSemaphorePermit> {
        let pool = self.pools(plugin).of(long);
        let slot = timeout_at(deadline, pool.acquire_owned())
            .await
            .ok()?
            .ok()?;
        loop {
            let Err(pause) = self.rate.take(plugin) else {
                return Some(slot);
            };
            let ready = Instant::now() + pause;
            if ready > deadline {
                return None;
            }
            sleep_until(ready).await;
        }
    }
}
