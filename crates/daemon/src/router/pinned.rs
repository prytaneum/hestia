use proto::error::{EntryKind, EntryTarget};

/// What the plugin gate scope-checked. A handler resolves the same names again,
/// so one that now means another entry (renamed in between) is refused rather
/// than acted on.
#[derive(Clone, Debug, Default)]
pub struct Pinned(Vec<(EntryTarget, String)>);

impl Pinned {
    pub fn new(pins: Vec<(EntryTarget, String)>) -> Self {
        Pinned(pins)
    }

    /// A reference the gate never saw is refused, not waved through.
    pub fn holds(&self, kind: EntryKind, reference: &str, id: &str) -> bool {
        self.0.is_empty()
            || self.0.iter().any(|(target, pinned)| {
                target.kind == kind && target.entry == reference && pinned == id
            })
    }
}
