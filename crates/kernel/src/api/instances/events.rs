use std::sync::Arc;

use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::instances::{
    on_instance_changed as changed, on_instance_exited as exited, on_instance_launched as launched,
};
use crate::registry::Point;
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::State;
use crate::Plugins;

pub const LAUNCHED: &str = "hestia:instances/on-instance-launched@0.1.0";
pub const EXITED: &str = "hestia:instances/on-instance-exited@0.1.0";
pub const CHANGED: &str = "hestia:instances/on-instance-changed@0.1.0";

enum Occurred {
    Launched {
        session: String,
    },
    Exited {
        session: String,
        played_seconds: i64,
    },
    Changed,
}

struct Event {
    instance: [String; 1],
    occurred: Occurred,
}

impl Extension for Event {
    fn budget(&self) -> Budget {
        Budget::Event
    }

    fn call<'a>(
        &'a self,
        store: &'a mut Store<State>,
        loaded: &'a Instance,
        pre: &'a InstancePre<State>,
    ) -> Outcome<'a> {
        Box::pin(async move {
            let instance = self.instance[0].clone();
            match &self.occurred {
                Occurred::Launched { session } => {
                    let topic = launched::GuestIndices::new(pre)?.load(&mut *store, loaded)?;
                    let event = launched::Launched {
                        instance,
                        session: session.clone(),
                    };
                    topic.call_handle(&mut *store, &event).await
                }
                Occurred::Exited {
                    session,
                    played_seconds,
                } => {
                    let topic = exited::GuestIndices::new(pre)?.load(&mut *store, loaded)?;
                    let event = exited::Exited {
                        instance,
                        session: session.clone(),
                        played_seconds: *played_seconds,
                    };
                    topic.call_handle(&mut *store, &event).await
                }
                Occurred::Changed => {
                    let topic = changed::GuestIndices::new(pre)?.load(&mut *store, loaded)?;
                    topic
                        .call_handle(&mut *store, &changed::Changed { instance })
                        .await
                }
            }
        })
    }
}

impl Point for Event {
    fn interface(&self) -> &'static str {
        match self.occurred {
            Occurred::Launched { .. } => LAUNCHED,
            Occurred::Exited { .. } => EXITED,
            Occurred::Changed => CHANGED,
        }
    }

    fn entries(&self) -> &[String] {
        &self.instance
    }

    fn payload(&self) -> Option<serde_json::Value> {
        let instance = self.instance[0].clone();
        let event = match &self.occurred {
            Occurred::Launched { session } => serde_json::to_value(launched::Launched {
                instance,
                session: session.clone(),
            }),
            Occurred::Exited {
                session,
                played_seconds,
            } => serde_json::to_value(exited::Exited {
                instance,
                session: session.clone(),
                played_seconds: *played_seconds,
            }),
            Occurred::Changed => serde_json::to_value(changed::Changed { instance }),
        };
        event.ok()
    }
}

impl Plugins {
    fn instance_event(self: &Arc<Self>, instance: &str, occurred: Occurred) {
        self.publish(Arc::new(Event {
            instance: [instance.to_owned()],
            occurred,
        }));
    }

    /// `instance` is a stable id; only plugins with it in scope hear the event.
    pub fn instance_launched(self: &Arc<Self>, instance: &str, session: &str) {
        self.instance_event(
            instance,
            Occurred::Launched {
                session: session.to_owned(),
            },
        );
    }

    pub fn instance_exited(self: &Arc<Self>, instance: &str, session: &str, played_seconds: i64) {
        self.instance_event(
            instance,
            Occurred::Exited {
                session: session.to_owned(),
                played_seconds,
            },
        );
    }

    pub fn instance_changed(self: &Arc<Self>, instance: &str) {
        self.instance_event(instance, Occurred::Changed);
    }
}
