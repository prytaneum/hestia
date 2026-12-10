use wasmtime::ResourceLimiter;

const TABLE_ELEMENTS: usize = 100_000;
pub(in crate::runtime) const MEMORIES_PER_STORE: usize = 2;
pub(in crate::runtime) const TABLES_PER_STORE: usize = 2;
pub(in crate::runtime) const CORE_INSTANCES_PER_STORE: usize = 4;

// A refused growth is reported to the guest as a failed `memory.grow`; `exceeded` lets the
// host tell that trap from any other.
pub(in crate::runtime) struct MemoryCap {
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
