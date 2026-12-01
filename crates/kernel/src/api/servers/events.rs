use std::sync::Arc;

use wasmtime::component::{Instance, InstancePre};
use wasmtime::Store;

use super::bindings::exports::hestia::servers::{
    on_server_changed, on_server_ready, on_server_started, on_server_stopped,
};
use crate::registry::Point;
use crate::runtime::extension::{Budget, Extension, Outcome};
use crate::runtime::State;
use crate::Plugins;

pub const ON_SERVER_STARTED: &str = "hestia:servers/on-server-started@0.1.0";
pub const ON_SERVER_READY: &str = "hestia:servers/on-server-ready@0.1.0";
pub const ON_SERVER_STOPPED: &str = "hestia:servers/on-server-stopped@0.1.0";
pub const ON_SERVER_CHANGED: &str = "hestia:servers/on-server-changed@0.1.0";

enum Told {
    Started,
    Ready,
    Stopped {
        success: bool,
        exit_code: Option<i32>,
    },
    Changed,
}

struct ServerEvent {
    server: [String; 1],
    told: Told,
}

impl Extension for ServerEvent {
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
            let server = self.server[0].clone();
            match &self.told {
                Told::Started => {
                    let topic =
                        on_server_started::GuestIndices::new(pre)?.load(&mut *store, instance)?;
                    topic
                        .call_handle(&mut *store, &on_server_started::Started { server })
                        .await
                }
                Told::Ready => {
                    let topic =
                        on_server_ready::GuestIndices::new(pre)?.load(&mut *store, instance)?;
                    topic
                        .call_handle(&mut *store, &on_server_ready::Ready { server })
                        .await
                }
                Told::Stopped { success, exit_code } => {
                    let topic =
                        on_server_stopped::GuestIndices::new(pre)?.load(&mut *store, instance)?;
                    topic
                        .call_handle(
                            &mut *store,
                            &on_server_stopped::Stopped {
                                server,
                                success: *success,
                                exit_code: *exit_code,
                            },
                        )
                        .await
                }
                Told::Changed => {
                    let topic =
                        on_server_changed::GuestIndices::new(pre)?.load(&mut *store, instance)?;
                    topic
                        .call_handle(&mut *store, &on_server_changed::Changed { server })
                        .await
                }
            }
        })
    }
}

impl Point for ServerEvent {
    fn interface(&self) -> &'static str {
        match self.told {
            Told::Started => ON_SERVER_STARTED,
            Told::Ready => ON_SERVER_READY,
            Told::Stopped { .. } => ON_SERVER_STOPPED,
            Told::Changed => ON_SERVER_CHANGED,
        }
    }

    fn entries(&self) -> &[String] {
        &self.server
    }

    fn payload(&self) -> Option<serde_json::Value> {
        let server = self.server[0].clone();
        let event = match &self.told {
            Told::Started => serde_json::to_value(on_server_started::Started { server }),
            Told::Ready => serde_json::to_value(on_server_ready::Ready { server }),
            Told::Stopped { success, exit_code } => {
                serde_json::to_value(on_server_stopped::Stopped {
                    server,
                    success: *success,
                    exit_code: *exit_code,
                })
            }
            Told::Changed => serde_json::to_value(on_server_changed::Changed { server }),
        };
        event.ok()
    }
}

impl Plugins {
    fn tell_server(self: &Arc<Self>, server: &str, told: Told) {
        self.publish(Arc::new(ServerEvent {
            server: [server.to_owned()],
            told,
        }));
    }

    /// `server` is a stable id; a plugin hears it only when that server is in its entries scope.
    pub fn server_started(self: &Arc<Self>, server: &str) {
        self.tell_server(server, Told::Started);
    }

    pub fn server_ready(self: &Arc<Self>, server: &str) {
        self.tell_server(server, Told::Ready);
    }

    pub fn server_stopped(self: &Arc<Self>, server: &str, success: bool, exit_code: Option<i32>) {
        self.tell_server(server, Told::Stopped { success, exit_code });
    }

    pub fn server_changed(self: &Arc<Self>, server: &str) {
        self.tell_server(server, Told::Changed);
    }
}
