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

struct Pools {
    short: Arc<Semaphore>,
    long: Arc<Semaphore>,
}

/// The calls a plugin's UI module has in flight: a pool for each kind, so a create or a backup
/// never starves a read, and a rate over both.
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

    /// A slot in the plugin's short or long pool and a token of its rate, or `None`.
    fn admit(&self, plugin: &str, long: bool) -> Option<OwnedSemaphorePermit> {
        let pools = self.pools(plugin);
        let pool = if long { &pools.long } else { &pools.short };
        let slot = pool.clone().try_acquire_owned().ok()?;
        self.rate.spend(plugin).then_some(slot)
    }
}

impl Sandbox {
    /// Runs one function of a UI interface as the plugin, on the adapter a WASM import uses. `long`
    /// is the function's `@long` mark; a call over its pool or over the rate answers `Busy`.
    /// `args` and the answer are in serde's shape of the bindings.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_call_never_takes_a_short_slot_nor_a_short_call_a_long_one() {
        let calls = UiCalls::default();
        let short: Vec<_> = (0..SHORT_CALLS)
            .map(|_| calls.admit("p", false).expect("a short slot"))
            .collect();
        assert!(calls.admit("p", false).is_none(), "the short pool is full");
        let long: Vec<_> = (0..LONG_CALLS)
            .map(|_| calls.admit("p", true).expect("a long slot"))
            .collect();
        assert!(calls.admit("p", true).is_none(), "the long pool is full");
        drop(short);
        assert!(calls.admit("p", false).is_some());
        assert!(calls.admit("q", true).is_some(), "another plugin's pools");
        drop(long);
    }
}
