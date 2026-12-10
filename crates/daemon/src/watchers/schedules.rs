//! Runs the plugins' own schedules as they come due.

use std::sync::Arc;
use std::time::Duration;

use super::ticks;
use crate::runtime::Runtime;

const TICK: Duration = Duration::from_secs(60);

pub fn spawn_plugin_schedules(runtime: Arc<Runtime>) {
    tokio::spawn(async move {
        let mut tick = ticks(TICK);
        loop {
            tick.tick().await;
            runtime
                .plugins()
                .run_due(common::now_unix().max(0) as u64)
                .await;
        }
    });
}
