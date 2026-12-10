use std::sync::Arc;

use proto::error::EntryKind;

use super::bindings::exports::hestia::content::on_content_changed;
use super::bindings::hestia::content::types as wit;
use crate::registry::topic;
use crate::Plugins;

pub(crate) const ON_CONTENT_CHANGED: &str = "hestia:content/on-content-changed@0.1.0";

topic!(wit::Entry, on_content_changed, ON_CONTENT_CHANGED, id);

impl Plugins {
    /// `entry` is a stable id; only plugins with it in scope hear the event.
    pub fn content_changed(self: &Arc<Self>, kind: EntryKind, entry: &str) {
        self.publish(Arc::new(wit::Entry {
            kind: kind.into(),
            id: entry.to_owned(),
        }));
    }
}
