use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use super::host::{Call, State};
use super::limits::MemoryCap;
use super::reach::Reach;
use super::wakeups::Wakeups;
use super::{GuestError, Sandbox};
use crate::api::Chain;

const SHORT_CALLS: usize = 8;
const LONG_CALLS: usize = 2;
const CALLS_PER_SECOND: f64 = 50.0;
pub(crate) const SUBSCRIPTIONS_PER_CONNECTION: usize = 64;

struct Pools {
    short: Arc<Semaphore>,
    long: Arc<Semaphore>,
}

pub(super) struct UiCalls {
    rate: Wakeups,
    pools: Mutex<HashMap<String, Arc<Pools>>>,
}

impl Default for UiCalls {
    fn default() -> Self {
        UiCalls {
            rate: Wakeups::new(CALLS_PER_SECOND, CALLS_PER_SECOND),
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

    fn admit(&self, plugin: &str, long: bool) -> Option<OwnedSemaphorePermit> {
        let pools = self.pools(plugin);
        let pool = if long { &pools.long } else { &pools.short };
        let slot = pool.clone().try_acquire_owned().ok()?;
        self.rate.spend(plugin).then_some(slot)
    }
}

impl Sandbox {
    pub(crate) fn spend_ui_call(&self, plugin: &str) -> bool {
        self.ui.rate.spend(plugin)
    }

    /// `args` and the answer are in serde's shape of the bindings, not the wire's.
    pub(crate) async fn call_ui(
        &self,
        plugin: &str,
        reach: Arc<Reach>,
        long: bool,
        site: (&str, &str),
        args: Vec<Value>,
    ) -> Result<Value, GuestError> {
        let Some(_slot) = self.ui.admit(plugin, long) else {
            tracing::warn!(plugin, long, "a UI call over its pool or rate");
            return Err(GuestError::Busy);
        };
        let chain = Chain::default()
            .enter(plugin)
            .map_err(|error| GuestError::Failed(error.to_string()))?;
        let call = Call {
            person: true,
            ui: true,
            chain,
            ..Call::default()
        };
        let mut state = State::new(
            plugin,
            self.online.load(Ordering::Relaxed),
            MemoryCap::new(self.limits.memory_bytes),
            self.shared.clone(),
            call,
            reach,
        );
        crate::api::dispatch(&mut state, site.0, site.1, args).await
    }
}
