use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use proto::plugin::PluginState;
use tokio::sync::Notify;

use super::guests::Guest;
use super::{Kind, Plugins};
use crate::api::reason::{shown, Vetoed};
use crate::api::Chain;
use crate::grant::{unversioned, Gate};
use crate::runtime::Extension;

const INBOX: usize = 256;

pub(crate) trait Point: Extension {
    fn interface(&self) -> &'static str;

    fn entries(&self) -> &[String] {
        &[]
    }

    /// The event in serde's shape of the bindings, for a UI subscription; a point with none is not
    /// offered to one.
    fn payload(&self) -> Option<serde_json::Value> {
        None
    }
}

pub(crate) trait Hook: Point {
    /// The reason, once a plugin has stopped what the hook is about.
    fn veto(&self) -> Option<String>;
}

/// Makes a binding's own type the event of `$interface`, about the entry its `$entry` names, so
/// a guest and a UI subscription are told the same thing.
macro_rules! topic {
    ($payload:ty, $guest:ident, $interface:expr, $entry:ident) => {
        impl crate::runtime::Extension for $payload {
            fn budget(&self) -> crate::runtime::Budget {
                crate::runtime::Budget::Event
            }

            fn call<'a>(
                &'a self,
                store: &'a mut wasmtime::Store<crate::runtime::State>,
                instance: &'a wasmtime::component::Instance,
                pre: &'a wasmtime::component::InstancePre<crate::runtime::State>,
            ) -> crate::runtime::extension::Outcome<'a> {
                Box::pin(async move {
                    let topic = $guest::GuestIndices::new(pre)?.load(&mut *store, instance)?;
                    topic.call_handle(&mut *store, self).await
                })
            }
        }

        impl crate::registry::Point for $payload {
            fn interface(&self) -> &'static str {
                $interface
            }

            fn entries(&self) -> &[String] {
                std::slice::from_ref(&self.$entry)
            }

            fn payload(&self) -> Option<serde_json::Value> {
                serde_json::to_value(self).ok()
            }
        }
    };
}
pub(crate) use topic;

#[derive(Default)]
pub(crate) struct Inbox {
    queue: Mutex<VecDeque<Arc<dyn Point>>>,
    scheduled: AtomicBool,
    dropped: AtomicUsize,
    idle: Notify,
}

impl Inbox {
    fn queue(&self) -> std::sync::MutexGuard<'_, VecDeque<Arc<dyn Point>>> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn push(&self, event: Arc<dyn Point>, plugin: &str) {
        let mut queue = self.queue();
        if queue.len() >= INBOX {
            queue.pop_front();
            if self.dropped.fetch_add(1, Ordering::Relaxed) == 0 {
                tracing::warn!(plugin, "inbox full; the oldest events are dropped");
            }
        }
        queue.push_back(event);
    }

    fn pop(&self) -> Option<Arc<dyn Point>> {
        self.queue().pop_front()
    }

    fn clear(&self) -> usize {
        let mut queue = self.queue();
        let cleared = queue.len();
        queue.clear();
        cleared
    }

    fn schedule(&self) -> bool {
        !self.scheduled.swap(true, Ordering::AcqRel)
    }
}

/// The wire table lists an exported interface as a topic exactly when it is named `on-*`.
fn is_topic(point: &dyn Point) -> bool {
    let name = point.interface().rsplit('/').next().unwrap_or_default();
    name.starts_with("on-")
}

impl Plugins {
    pub(crate) fn publish(self: &Arc<Self>, event: Arc<dyn Point>) {
        debug_assert!(
            is_topic(&*event),
            "{}: a topic is named on-*",
            event.interface()
        );
        for guest in self.exporters(&*event) {
            guest.inbox.push(event.clone(), &guest.id);
            if guest.inbox.schedule() {
                let plugins = self.clone();
                tokio::spawn(async move { plugins.drain(guest).await });
            }
        }
        self.offer_ui(&*event);
    }

    pub async fn settle(&self) {
        let guests: Vec<_> = self
            .slots()
            .iter()
            .filter_map(|slot| match &slot.kind {
                Kind::Guest(guest) => Some(guest.clone()),
                _ => None,
            })
            .collect();
        for guest in guests {
            loop {
                let idle = guest.inbox.idle.notified();
                if !guest.inbox.scheduled.load(Ordering::Acquire) {
                    break;
                }
                idle.await;
            }
        }
    }

    pub(crate) async fn fold(&self, hook: &dyn Hook, chain: &Chain) -> Option<Vetoed> {
        debug_assert!(
            !is_topic(hook),
            "{}: a hook is not named on-*",
            hook.interface()
        );
        let mut guests = self.exporters(hook);
        guests.sort_by(|a, b| a.id.cmp(&b.id));
        let sandbox = self.sandbox().ok()?;
        for guest in guests {
            let Some((guest, loaded)) = self.running(&guest.id) else {
                continue;
            };
            let outcome = sandbox.extend(&loaded, chain.clone(), hook).await;
            if let Err(error) = self.settled(&guest.id, outcome) {
                tracing::warn!(
                    plugin = guest.id,
                    error = shown(&error.to_string()),
                    "hook skipped"
                );
                continue;
            }
            if let Some(reason) = hook.veto() {
                tracing::info!(plugin = guest.id, "hook vetoed");
                return Some(Vetoed {
                    plugin: guest.id.clone(),
                    reason: shown(&reason),
                });
            }
        }
        None
    }

    async fn drain(&self, guest: Arc<Guest>) {
        loop {
            self.deliver(&guest).await;
            let dropped = guest.inbox.dropped.swap(0, Ordering::Relaxed);
            if dropped > 0 {
                tracing::warn!(
                    plugin = guest.id,
                    dropped,
                    "events were dropped from a full inbox"
                );
            }
            guest.inbox.scheduled.store(false, Ordering::Release);
            if guest.inbox.queue().is_empty() || !guest.inbox.schedule() {
                break;
            }
        }
        guest.inbox.idle.notify_waiters();
    }

    async fn deliver(&self, guest: &Arc<Guest>) {
        let Ok(sandbox) = self.sandbox() else {
            guest.inbox.clear();
            return;
        };
        while let Some(event) = guest.inbox.pop() {
            while let Err(wait) = sandbox.spend_event(&guest.id) {
                tokio::time::sleep(wait).await;
            }
            let Some((running, loaded)) = self.running(&guest.id) else {
                guest.inbox.clear();
                return;
            };
            if !Arc::ptr_eq(&running, guest) {
                guest.inbox.clear();
                return;
            }
            if !self.hears(guest, &*event) {
                tracing::debug!(plugin = guest.id, "event no longer heard; skipped");
                continue;
            }
            let told = sandbox.extend(&loaded, Chain::default(), &*event).await;
            if let Err(error) = self.settled(&guest.id, told) {
                tracing::warn!(
                    plugin = guest.id,
                    error = shown(&error.to_string()),
                    "plugin failed an event"
                );
            }
        }
    }

    fn hears(&self, guest: &Guest, point: &dyn Point) -> bool {
        let interface = point.interface();
        let permission = match self.table.gate(unversioned(interface)) {
            Gate::Needs(permission) => Some(permission.name),
            Gate::Open => None,
            Gate::Unknown => return false,
        };
        guest.loaded().is_some_and(|loaded| {
            loaded.exports(interface) && permission.is_none_or(|name| loaded.holds(name))
        }) && guest.entries.refused(point.entries()).is_none()
    }

    fn exporters(&self, point: &dyn Point) -> Vec<Arc<Guest>> {
        self.slots()
            .iter()
            .filter_map(|slot| match &slot.kind {
                Kind::Guest(guest)
                    if slot.state == PluginState::Enabled && self.hears(guest, point) =>
                {
                    Some(guest.clone())
                }
                _ => None,
            })
            .collect()
    }
}
