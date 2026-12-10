use std::sync::Arc;

use super::bindings::exports::hestia::instances::{
    on_instance_changed as changed, on_instance_exited as exited, on_instance_launched as launched,
};
use crate::registry::topic;
use crate::Plugins;

pub const LAUNCHED: &str = "hestia:instances/on-instance-launched@0.1.0";
pub const EXITED: &str = "hestia:instances/on-instance-exited@0.1.0";
pub const CHANGED: &str = "hestia:instances/on-instance-changed@0.1.0";

topic!(launched::Launched, launched, LAUNCHED, instance);
topic!(exited::Exited, exited, EXITED, instance);
topic!(changed::Changed, changed, CHANGED, instance);

impl Plugins {
    /// `instance` is a stable id; only plugins with it in scope hear the event.
    pub fn instance_launched(self: &Arc<Self>, instance: &str, session: &str) {
        self.publish(Arc::new(launched::Launched {
            instance: instance.to_owned(),
            session: session.to_owned(),
        }));
    }

    pub fn instance_exited(self: &Arc<Self>, instance: &str, session: &str, played_seconds: i64) {
        self.publish(Arc::new(exited::Exited {
            instance: instance.to_owned(),
            session: session.to_owned(),
            played_seconds,
        }));
    }

    pub fn instance_changed(self: &Arc<Self>, instance: &str) {
        self.publish(Arc::new(changed::Changed {
            instance: instance.to_owned(),
        }));
    }
}
