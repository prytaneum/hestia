//! Background work the daemon starts on its own.

mod metrics;
mod network;
mod ready;
mod repositories;
mod scheduler;
mod schedules;
mod updates;

use std::time::Duration;

use tokio::time::{Interval, MissedTickBehavior};

pub use metrics::spawn_metrics_sampler;
pub use network::spawn_network_watcher;
pub use ready::spawn_ready_watcher;
pub use repositories::watch_plugin_repositories;
pub use scheduler::spawn_task_scheduler;
pub use schedules::spawn_plugin_schedules;
pub use updates::spawn_update_watcher;

/// A tick that was missed is delayed, not made up in a burst.
fn ticks(every: Duration) -> Interval {
    let mut tick = tokio::time::interval(every);
    tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
    tick
}
