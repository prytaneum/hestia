use serde::{Deserialize, Serialize};

/// The parts of an entry's on-disk footprint; whatever they do not cover is the
/// rest of the total.
#[derive(Serialize, Deserialize, Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(default, rename_all = "camelCase")]
pub struct DiskBreakdown {
    pub worlds_bytes: u64,
    pub content_bytes: u64,
    pub backups_bytes: u64,
}

impl DiskBreakdown {
    pub fn other_bytes(&self, total_bytes: u64) -> u64 {
        total_bytes.saturating_sub(self.worlds_bytes + self.content_bytes + self.backups_bytes)
    }
}
