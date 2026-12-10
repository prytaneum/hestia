//! The entities one request resolved, so the `changed` event it publishes can
//! name them. A handler never builds the list: resolving an entry through the
//! guards records its stable id, because a caller may have named it by display
//! name and a rename changes the id.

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

    pub fn instances(&self) -> Vec<String> {
        self.of(EntryKind::Instance)
    }

    pub fn servers(&self) -> Vec<String> {
        self.of(EntryKind::Server)
    }

    fn of(&self, wanted: EntryKind) -> Vec<String> {
        let resolved = self.0.lock().unwrap();
        resolved
            .iter()
            .filter(|(_, kind)| **kind == wanted)
            .map(|(id, _)| id.clone())
            .collect()
    }
}
