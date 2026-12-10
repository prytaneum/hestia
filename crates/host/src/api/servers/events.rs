use std::sync::Arc;

use super::bindings::exports::hestia::servers::{
    on_server_changed, on_server_ready, on_server_started, on_server_stopped,
};
use crate::registry::topic;
use crate::Plugins;

pub const ON_SERVER_STARTED: &str = "hestia:servers/on-server-started@0.1.0";
pub const ON_SERVER_READY: &str = "hestia:servers/on-server-ready@0.1.0";
pub const ON_SERVER_STOPPED: &str = "hestia:servers/on-server-stopped@0.1.0";
pub const ON_SERVER_CHANGED: &str = "hestia:servers/on-server-changed@0.1.0";

topic!(
    on_server_started::Started,
    on_server_started,
    ON_SERVER_STARTED,
    server
);
topic!(
    on_server_ready::Ready,
    on_server_ready,
    ON_SERVER_READY,
    server
);
topic!(
    on_server_stopped::Stopped,
    on_server_stopped,
    ON_SERVER_STOPPED,
    server
);
topic!(
    on_server_changed::Changed,
    on_server_changed,
    ON_SERVER_CHANGED,
    server
);

impl Plugins {
    /// `server` is a stable id; a plugin hears it only when that server is in its entries scope.
    pub fn server_started(self: &Arc<Self>, server: &str) {
        self.publish(Arc::new(on_server_started::Started {
            server: server.to_owned(),
        }));
    }

    pub fn server_ready(self: &Arc<Self>, server: &str) {
        self.publish(Arc::new(on_server_ready::Ready {
            server: server.to_owned(),
        }));
    }

    pub fn server_stopped(self: &Arc<Self>, server: &str, success: bool, exit_code: Option<i32>) {
        self.publish(Arc::new(on_server_stopped::Stopped {
            server: server.to_owned(),
            success,
            exit_code,
        }));
    }

    pub fn server_changed(self: &Arc<Self>, server: &str) {
        self.publish(Arc::new(on_server_changed::Changed {
            server: server.to_owned(),
        }));
    }
}
