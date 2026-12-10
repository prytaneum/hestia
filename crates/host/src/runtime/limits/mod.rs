//! What bounds a guest: its memory and time budgets, concurrency, rates and disk.

pub(super) mod admission;
pub(super) mod buckets;
pub(super) mod memory;
pub(super) mod pause;
pub(super) mod pools;
pub(super) mod quota;
pub(super) mod ticker;

use std::time::Duration;

#[derive(Debug, Clone)]
pub struct Limits {
    pub(super) init_timeout: Duration,
    pub(super) event_timeout: Duration,
    pub(super) hook_timeout: Duration,
    pub(super) command_timeout: Duration,
    pub(super) request_timeout: Duration,
    pub(super) event_burst: f64,
    pub(super) event_refill_per_second: f64,
    pub(super) cancel_grace: Duration,
    pub(super) notice_burst: f64,
    pub(super) notice_refill_per_second: f64,
    pub(super) memory_bytes: usize,
    pub(super) calls_per_plugin: usize,
    pub(super) calls_total: usize,
    pub(super) pool_slots: usize,
    pub(super) data_quota: u64,
    pub(super) traps_to_disable: usize,
    pub(super) trap_window: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            init_timeout: Duration::from_secs(10),
            event_timeout: Duration::from_secs(5),
            hook_timeout: Duration::from_secs(2),
            command_timeout: Duration::from_secs(60 * 60),
            request_timeout: Duration::from_secs(10),
            event_burst: buckets::BURST,
            event_refill_per_second: buckets::REFILL_PER_SECOND,
            cancel_grace: Duration::from_secs(5),
            notice_burst: super::imports::notify::BURST,
            notice_refill_per_second: super::imports::notify::REFILL_PER_SECOND,
            memory_bytes: 256 << 20,
            calls_per_plugin: 4,
            calls_total: 16,
            pool_slots: 16,
            data_quota: quota::DATA_QUOTA,
            traps_to_disable: 3,
            trap_window: Duration::from_secs(10 * 60),
        }
    }
}

impl Limits {
    /// Includes any wait for a call slot and excludes any wait on a person.
    pub fn with_timeout(self, budget: Duration) -> Self {
        Limits {
            init_timeout: budget,
            event_timeout: budget,
            hook_timeout: budget,
            command_timeout: budget,
            request_timeout: budget,
            ..self
        }
    }

    pub fn with_event_budget(self, burst: f64, refill_per_second: f64) -> Self {
        Limits {
            event_burst: burst,
            event_refill_per_second: refill_per_second,
            ..self
        }
    }

    pub fn with_notice_budget(self, burst: f64, refill_per_second: f64) -> Self {
        Limits {
            notice_burst: burst,
            notice_refill_per_second: refill_per_second,
            ..self
        }
    }

    /// A call that finds the pool full fails with `Exhausted`.
    pub fn with_pool_slots(self, slots: usize) -> Self {
        Limits {
            pool_slots: slots,
            ..self
        }
    }

    pub fn with_data_quota(self, bytes: u64) -> Self {
        Limits {
            data_quota: bytes,
            ..self
        }
    }

    pub fn with_cancel_grace(self, grace: Duration) -> Self {
        Limits {
            cancel_grace: grace,
            ..self
        }
    }
}
