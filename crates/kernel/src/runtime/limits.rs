use std::time::Duration;

use wasmtime::ResourceLimiter;

pub(super) const TICK: Duration = Duration::from_millis(10);

const TABLE_ELEMENTS: usize = 100_000;
pub(super) const MEMORIES_PER_STORE: usize = 2;
pub(super) const TABLES_PER_STORE: usize = 2;
pub(super) const CORE_INSTANCES_PER_STORE: usize = 4;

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
    /// `init` 10 s, an event 5 s, a hook 2 s, a UI request 10 s, a command an hour plus 5 s after its job is cancelled;
    /// 256 MiB per call; 4 calls per plugin, 16 overall; 8 GiB of data per plugin; three traps in ten minutes disable
    /// it.
    fn default() -> Self {
        Limits {
            init_timeout: Duration::from_secs(10),
            event_timeout: Duration::from_secs(5),
            hook_timeout: Duration::from_secs(2),
            command_timeout: Duration::from_secs(60 * 60),
            request_timeout: Duration::from_secs(10),
            event_burst: super::wakeups::BURST,
            event_refill_per_second: super::wakeups::REFILL_PER_SECOND,
            cancel_grace: Duration::from_secs(5),
            notice_burst: super::notify::BURST,
            notice_refill_per_second: super::notify::REFILL_PER_SECOND,
            memory_bytes: 256 << 20,
            calls_per_plugin: 4,
            calls_total: 16,
            pool_slots: 16,
            data_quota: super::quota::DATA_QUOTA,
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

// A refused growth is reported to the guest as a failed `memory.grow`; `exceeded` lets the
// host tell that trap from any other.
pub(super) struct MemoryCap {
    max: usize,
    held: usize,
    pub exceeded: bool,
}

impl MemoryCap {
    pub fn new(max: usize) -> Self {
        MemoryCap {
            max,
            held: 0,
            exceeded: false,
        }
    }
}

impl ResourceLimiter for MemoryCap {
    fn memory_growing(
        &mut self,
        current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        let total = self.held.saturating_add(desired.saturating_sub(current));
        let allowed = desired <= self.max && total <= self.max;
        match allowed {
            true => self.held = total,
            false => self.exceeded = true,
        }
        Ok(allowed)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(desired <= TABLE_ELEMENTS)
    }

    fn memories(&self) -> usize {
        MEMORIES_PER_STORE
    }

    fn tables(&self) -> usize {
        TABLES_PER_STORE
    }

    fn instances(&self) -> usize {
        CORE_INSTANCES_PER_STORE
    }
}
