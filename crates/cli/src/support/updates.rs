//! The known-content-updates column of the server and instance views.

use std::collections::HashMap;

use client::proto::error::EntryKind;
use client::Client;

use crate::ui::Cell;

/// By entry id, and empty when the daemon cannot say: a list view must not fail
/// over one column.
pub async fn update_counts(client: &Client, kind: EntryKind) -> HashMap<String, usize> {
    match client.content().available_updates(kind).await {
        Ok(entries) => entries
            .into_iter()
            .map(|e| {
                let count = e.updates.iter().filter(|u| u.updatable).count();
                (e.target.entry, count)
            })
            .collect(),
        Err(e) => {
            tracing::debug!(error = %e, "no update counts");
            HashMap::new()
        }
    }
}

pub fn updates_cell(counts: &HashMap<String, usize>, id: &str) -> Cell {
    match counts.get(id).filter(|n| **n > 0) {
        Some(count) => Cell::count(*count),
        None => Cell::absent("-"),
    }
}
