//! Two loops: one asks the engine to confirm a stale reachability state, the
//! other forwards transitions the moment they happen, including those a real
//! request observed between ticks.

use std::sync::Arc;
use std::time::Duration;

use proto::daemon::{NetworkState, NetworkStatus};

use super::ticks;
use crate::runtime::Runtime;

const TICK: Duration = Duration::from_secs(5);

fn tell_plugins(runtime: &Runtime, status: &NetworkStatus) {
    if let Some(sandbox) = runtime.sandbox() {
        sandbox.set_online(status.state == NetworkState::Online && !status.offline_mode);
    }
}

pub fn spawn_network_watcher(runtime: Arc<Runtime>) {
    tell_plugins(&runtime, &runtime.engine().network().status());
    let refresher = runtime.clone();
    tokio::spawn(async move {
        let mut tick = ticks(TICK);
        loop {
            tick.tick().await;
            refresher.engine().network().refresh().await;
        }
    });

    tokio::spawn(async move {
        let mut states = runtime.engine().network().subscribe();
        loop {
            if states.changed().await.is_err() {
                return;
            }
            let status = states.borrow_and_update().clone();
            tell_plugins(&runtime, &status);
            runtime.hub().publish_topic(&status);
        }
    });
}
