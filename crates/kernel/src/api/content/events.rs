use std::sync::Arc;

use proto::error::EntryKind;
use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::content::on_content_changed::GuestIndices;
use super::bindings::hestia::content::types as wit;
use crate::registry::Point;
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::State;
use crate::Plugins;

pub(crate) const ON_CONTENT_CHANGED: &str = "hestia:content/on-content-changed@0.1.0";

struct ContentChanged {
    kind: EntryKind,
    entry: [String; 1],
}

impl Extension for ContentChanged {
    fn budget(&self) -> Budget {
        Budget::Event
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        instance: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let topic = GuestIndices::new(pre)?.load(&mut *store, instance)?;
            let entry = wit::Entry {
                kind: self.kind.into(),
                id: self.entry[0].clone(),
            };
            topic.call_handle(&mut *store, &entry).await
        })
    }
}

impl Point for ContentChanged {
    fn interface(&self) -> &'static str {
        ON_CONTENT_CHANGED
    }

    fn entries(&self) -> &[String] {
        &self.entry
    }

    fn payload(&self) -> Option<serde_json::Value> {
        serde_json::to_value(wit::Entry {
            kind: self.kind.into(),
            id: self.entry[0].clone(),
        })
        .ok()
    }
}

impl Plugins {
    /// `entry` is a stable id; only plugins with it in scope hear the event.
    pub fn content_changed(self: &Arc<Self>, kind: EntryKind, entry: &str) {
        self.publish(Arc::new(ContentChanged {
            kind,
            entry: [entry.to_owned()],
        }));
    }
}
