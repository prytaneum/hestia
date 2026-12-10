//! The entries one request resolved, so its `changed` event can name them by
//! stable id: a caller may use the display name, and a rename changes the id.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use proto::error::EntryKind;

#[derive(Clone, Default)]
pub struct Changed(Arc<Mutex<BTreeMap<String, EntryKind>>>);

impl Changed {
    pub fn add(&self, kind: EntryKind, id: &str) {
        self.0.lock().unwrap().insert(id.to_string(), kind);
    }

    pub fn ids(&self) -> Vec<String> {
        self.0.lock().unwrap().keys().cloned().collect()
    }

    pub fn entries(&self) -> Vec<(EntryKind, String)> {
        let resolved = self.0.lock().unwrap();
        resolved
            .iter()
            .map(|(id, kind)| (*kind, id.clone()))
            .collect()
    }
}
