//! Fans daemon events out to subscribed client connections (via the
//! `events.subscribe` channel). Each subscriber holds the sender for its
//! connection's writer task; a closed connection is pruned on the next publish.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use client::transport::protocol::{encode_event, Event};
use proto::Topic;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::mpsc::UnboundedSender;

struct Sub {
    conn_id: u64,
    out: UnboundedSender<String>,
    filter: Option<String>,
    draws_plugins: bool,
}

/// An in-process subscriber. It runs inside `publish`, so it must only filter
/// and enqueue, never block.
type Listener = Arc<dyn Fn(&str, &Value) + Send + Sync>;

#[derive(Default)]
pub struct EventHub {
    subs: Mutex<Vec<Sub>>,
    links: Mutex<HashMap<u64, UnboundedSender<String>>>,
    listeners: Mutex<Vec<(String, Listener)>>,
    last_subscriber_id: AtomicU64,
}

impl EventHub {
    /// A subscriber id no other connection or job watch holds.
    pub fn next_subscriber_id(&self) -> u64 {
        self.last_subscriber_id.fetch_add(1, Ordering::Relaxed) + 1
    }

    pub fn subscribe(
        &self,
        conn_id: u64,
        out: UnboundedSender<String>,
        filter: Option<String>,
        draws_plugins: bool,
    ) {
        tracing::debug!(
            conn = conn_id,
            filter = filter.as_deref(),
            "event subscription added"
        );
        self.subs.lock().unwrap().push(Sub {
            conn_id,
            out,
            filter,
            draws_plugins,
        });
    }

    /// Adds an in-process subscriber under `key`, replacing one already there.
    /// Keys must be unique per subscription, or a replaced one's cleanup removes the new.
    pub fn listen(&self, key: &str, listener: Listener) {
        let mut listeners = self.listeners.lock().unwrap();
        listeners.retain(|(held, _)| held != key);
        listeners.push((key.to_string(), listener));
    }

    pub fn unlisten(&self, key: &str) {
        self.listeners
            .lock()
            .unwrap()
            .retain(|(held, _)| held != key);
    }

    /// Whether any live subscriber takes every event (unfiltered) — only these
    /// receive an idless broadcast like `process.metrics`.
    pub fn has_broadcast_subscriber(&self) -> bool {
        self.open_subs().iter().any(|s| s.filter.is_none())
    }

    /// A subscriber counts when it takes every event or follows `run`.
    pub fn has_plugin_surface(&self, run: Option<&str>) -> bool {
        self.open_subs().iter().any(|s| {
            s.draws_plugins
                && match (&s.filter, run) {
                    (None, _) => true,
                    (Some(filter), Some(run)) => proto::wire::process_in_scope(filter, run),
                    (Some(_), None) => false,
                }
        })
    }

    fn open_subs(&self) -> MutexGuard<'_, Vec<Sub>> {
        let mut subs = self.subs.lock().unwrap();
        subs.retain(|s| !s.out.is_closed());
        subs
    }

    /// Makes the connection addressable by [`send_to`](Self::send_to), subscribed or not.
    pub fn attach(&self, conn_id: u64, out: UnboundedSender<String>) {
        self.links.lock().unwrap().insert(conn_id, out);
    }

    pub fn is_attached(&self, conn_id: u64) -> bool {
        self.links.lock().unwrap().contains_key(&conn_id)
    }

    /// Delivers `event` to one connection and no other; `false` when it has gone away.
    pub fn send_to(&self, conn_id: u64, event: &Event) -> bool {
        self.links
            .lock()
            .unwrap()
            .get(&conn_id)
            .is_some_and(|out| out.send(encode_event(event)).is_ok())
    }

    pub fn unsubscribe(&self, conn_id: u64) {
        self.links.lock().unwrap().remove(&conn_id);
        let mut subs = self.subs.lock().unwrap();
        let before = subs.len();
        subs.retain(|s| s.conn_id != conn_id);
        if subs.len() < before {
            tracing::debug!(conn = conn_id, "event subscriptions removed");
        }
    }

    /// Publish a topic as its own payload; one that fails to serialise is
    /// logged and dropped.
    pub fn publish_topic<T: Topic + Serialize>(&self, topic: &T) {
        match serde_json::to_value(topic) {
            Ok(payload) => self.publish(&Event {
                topic: T::TOPIC.to_string(),
                payload,
            }),
            Err(e) => tracing::warn!(topic = T::TOPIC, error = %e, "event not serialisable"),
        }
    }

    /// Deliver `event` to every matching subscriber, pruning any whose connection
    /// has gone away.
    pub fn publish(&self, event: &Event) {
        let id = event.payload.get("id").and_then(Value::as_str);
        tracing::trace!(topic = %event.topic, id, "publishing event");
        for (_, listener) in self.listeners.lock().unwrap().iter() {
            listener(&event.topic, &event.payload);
        }
        let frame = encode_event(event);
        let mut subs = self.subs.lock().unwrap();
        subs.retain(|sub| {
            if let Some(filter) = &sub.filter {
                if !id.is_some_and(|id| proto::wire::process_in_scope(filter, id)) {
                    return !sub.out.is_closed();
                }
            }
            sub.out.send(frame.clone()).is_ok()
        });
    }
}

/// The hub as the engine's supervisor sees it: a place to publish, with no
/// knowledge of the socket behind it.
impl engine::ProcessEvents for EventHub {
    fn publish(&self, topic: &str, payload: Value) {
        EventHub::publish(
            self,
            &Event {
                topic: topic.to_string(),
                payload,
            },
        );
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::sync::Arc;

    use proto::entry::ProcessSpec;
    use proto::error::EntryKind;
    use proto::wire::{instance_process_id, instance_session_id};

    use crate::runtime::Runtime;

    #[tokio::test]
    async fn following_an_instance_covers_its_later_sessions() {
        let home = tempfile::tempdir().unwrap();
        let engine = engine::Engine::new(Some(home.path()));
        let runtime = Arc::new(Runtime::over(engine, home.path().join("d.log")));
        let (tx, mut frames) = tokio::sync::mpsc::unbounded_channel();
        runtime
            .hub()
            .subscribe(1, tx, Some(instance_process_id("e2e")), false);

        let session = instance_session_id("e2e", 1);
        runtime
            .processes()
            .start_entry(
                EntryKind::Instance,
                ProcessSpec {
                    id: session.clone(),
                    program: "/bin/sh".into(),
                    args: vec!["-c".into(), "echo session".into()],
                    ..Default::default()
                },
            )
            .await
            .expect("the session starts");

        let mut topics = Vec::new();
        while let Some(frame) = frames.recv().await {
            let value: serde_json::Value = serde_json::from_str(&frame).unwrap();
            assert_eq!(value["payload"]["id"], session.as_str());
            topics.push(value["event"].as_str().unwrap().to_string());
            if topics.last().is_some_and(|topic| topic == "process.exit") {
                break;
            }
        }
        assert!(topics.contains(&"process.started".to_string()));
        assert!(topics.contains(&"process.output".to_string()));
    }
}
