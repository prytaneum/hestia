use std::time::Duration;

use minecraft::process::monitor_usage;
use tauri::{AppHandle, Emitter, Manager};
use uuid::Uuid;

use super::Processes;
use super::events::{USAGE_EVENT, UsageEvent};

const SAMPLE_INTERVAL: Duration = Duration::from_secs(1);

pub fn track(app: &AppHandle, id: Uuid, pid: u32) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut samples = monitor_usage(pid, SAMPLE_INTERVAL);
        while let Some(usage) = samples.recv().await {
            app.state::<Processes>().push_usage(id, usage);
            let _ = app.emit(USAGE_EVENT, UsageEvent { id, usage });
        }
    });
}
