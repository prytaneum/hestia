use std::num::NonZeroUsize;
use std::thread;
use std::time::Duration;
use ts_rs::TS;

use chrono::Utc;
use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy, Serialize, TS)]
pub struct Usage {
    pub time: i64,
    pub cpu: f32,
    pub memory: u64,
}

const CHANNEL_CAPACITY: usize = 4;

pub fn monitor_usage(pid: u32, interval: Duration) -> mpsc::Receiver<Usage> {
    let (sender, receiver) = mpsc::channel(CHANNEL_CAPACITY);
    let spawned = thread::Builder::new()
        .name(format!("usage-{pid}"))
        .spawn(move || {
            let Some(mut monitor) = UsageMonitor::new(pid) else {
                return;
            };
            loop {
                thread::sleep(interval);
                let Some(usage) = monitor.sample() else {
                    break;
                };
                if sender.blocking_send(usage).is_err() {
                    break;
                }
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(pid, %error, "failed to start usage monitor");
    }
    receiver
}

struct UsageMonitor {
    system: System,
    pid: Pid,
    cpus: f32,
}

impl UsageMonitor {
    fn new(pid: u32) -> Option<Self> {
        let system = System::new()
            .inspect_err(|error| tracing::warn!(%error, "process information unavailable"))
            .ok()?;
        let cpus = thread::available_parallelism().map_or(1, NonZeroUsize::get);
        let mut monitor = Self {
            system,
            pid: Pid::from_u32(pid),
            cpus: f32::from(u16::try_from(cpus).unwrap_or(u16::MAX)),
        };
        monitor.refresh();
        Some(monitor)
    }

    fn sample(&mut self) -> Option<Usage> {
        self.refresh();
        let process = self.system.process(self.pid)?;
        Some(Usage {
            time: Utc::now().timestamp_millis(),
            cpu: process.cpu_usage() / self.cpus,
            memory: process.memory(),
        })
    }

    fn refresh(&mut self) {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[self.pid]),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
    }
}
