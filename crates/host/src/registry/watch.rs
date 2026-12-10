use std::sync::atomic::Ordering;
use std::sync::{Arc, MutexGuard, PoisonError};

use proto::plugin::PluginFault;
use serde_json::Value;
use tokio::sync::mpsc;

use super::events::Point;
use super::guests::Guest;
use super::{find, Kind, Plugins};
use crate::error::UiFailure;
use crate::runtime::SUBSCRIPTIONS_PER_CONNECTION;
use crate::wire;
use kernel::grant::unversioned;

const INBOX: usize = 256;

pub(super) struct Watch {
    id: u64,
    owner: u64,
    plugin: String,
    interface: String,
    events: mpsc::Sender<Value>,
}

/// A UI module's subscription to a topic: events arrive on `events` until the subscription is
/// ended or its owner is dropped.
pub struct UiSubscription {
    pub id: u64,
    pub events: mpsc::Receiver<Value>,
}

impl Plugins {
    fn watching(&self) -> MutexGuard<'_, Vec<Watch>> {
        self.watching.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Admitted under the plugin's grant like a WASM export of the same topic. `owner` is whoever
    /// holds the subscription, so a closed connection can drop all of its own. A plugin holds at
    /// most 64 per owner and each spends a token of its call rate; `busy` over either.
    pub fn ui_subscribe(
        &self,
        owner: u64,
        plugin: &str,
        interface: &str,
    ) -> Result<UiSubscription, UiFailure> {
        let (guest, _) = self.enabled_ui(plugin)?;
        let Some(topic) = wire::ui().topic(interface) else {
            return Err(PluginFault::Denied(interface.to_owned()).into());
        };
        self.ui_permitted(&guest, interface)?;
        let sandbox = self.sandbox()?;
        let mut watching = self.watching();
        let held = watching
            .iter()
            .filter(|watch| watch.owner == owner && watch.plugin == guest.id)
            .count();
        if held >= SUBSCRIPTIONS_PER_CONNECTION || !sandbox.spend_ui_call(&guest.id) {
            tracing::warn!(
                plugin,
                interface,
                held,
                "a UI subscription over its cap or rate"
            );
            return Err(PluginFault::Busy.into());
        }
        let (events, receiver) = mpsc::channel(INBOX);
        let id = self.watch_ids.fetch_add(1, Ordering::Relaxed) + 1;
        watching.push(Watch {
            id,
            owner,
            plugin: guest.id.clone(),
            interface: topic.interface.clone(),
            events,
        });
        drop(watching);
        tracing::debug!(
            plugin,
            interface,
            subscription = id,
            "UI subscription added"
        );
        Ok(UiSubscription {
            id,
            events: receiver,
        })
    }

    /// Only the owner may end a subscription.
    pub fn ui_unsubscribe(&self, owner: u64, id: u64) {
        self.watching()
            .retain(|watch| !(watch.id == id && watch.owner == owner));
    }

    pub fn ui_drop_owner(&self, owner: u64) {
        let mut watching = self.watching();
        let before = watching.len();
        watching.retain(|watch| watch.owner != owner);
        if watching.len() < before {
            tracing::info!(
                owner,
                dropped = before - watching.len(),
                "UI subscriptions dropped with their connection"
            );
        }
    }

    fn hears_ui(&self, guest: &Arc<Guest>, interface: &str, point: &dyn Point) -> bool {
        self.ui_permitted(guest, interface).is_ok()
            && guest.entries.refused(point.entries()).is_none()
    }

    pub(super) fn offer_ui(&self, point: &dyn Point) {
        let interface = unversioned(point.interface());
        let table = wire::ui();
        let Some(topic) = table.topic(interface) else {
            return;
        };
        let targets: Vec<(u64, String, mpsc::Sender<Value>)> = self
            .watching()
            .iter()
            .filter(|watch| watch.interface == interface)
            .map(|watch| (watch.id, watch.plugin.clone(), watch.events.clone()))
            .collect();
        if targets.is_empty() {
            return;
        }
        let Some(event) = point.payload() else { return };
        let event = match table.to_wire(&topic.event, &event) {
            Ok(event) => event,
            Err(error) => {
                tracing::warn!(interface, %error, "a topic event does not fit its wire type");
                return;
            }
        };
        for (id, plugin, events) in targets {
            let guest = {
                let slots = self.slots();
                find(&slots, &plugin).ok().and_then(|index| {
                    match (&slots[index].kind, slots[index].state) {
                        (Kind::Guest(guest), proto::plugin::PluginState::Enabled) => {
                            Some(guest.clone())
                        }
                        _ => None,
                    }
                })
            };
            let Some(guest) = guest else { continue };
            if !self.hears_ui(&guest, interface, point) {
                continue;
            }
            if events.try_send(event.clone()).is_err() {
                tracing::warn!(
                    plugin,
                    interface,
                    subscription = id,
                    "a UI subscription's inbox is full or closed; an event is dropped"
                );
            }
        }
    }
}
