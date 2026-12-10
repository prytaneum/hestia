use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

use crate::runtime::bindings::hestia::kernel::log;
use crate::runtime::state::State;

const LOG_LINE_BYTES: usize = 4096;
const LOG_LINES_PER_CALL: usize = 1000;

#[derive(Clone)]
pub(crate) struct PluginLog {
    plugin: String,
    developer: Arc<AtomicBool>,
    lines: Arc<AtomicUsize>,
}

impl PluginLog {
    pub(in crate::runtime) fn new(plugin: &str, developer: Arc<AtomicBool>) -> Self {
        PluginLog {
            plugin: plugin.to_owned(),
            developer,
            lines: Arc::default(),
        }
    }

    fn spend(&self) -> bool {
        let line = self.lines.fetch_add(1, Ordering::Relaxed) + 1;
        if line == LOG_LINES_PER_CALL + 1 {
            tracing::warn!(
                plugin = self.plugin,
                "plugin log lines past {LOG_LINES_PER_CALL} in one call are dropped"
            );
        }
        line <= LOG_LINES_PER_CALL
    }

    pub(crate) fn denied(&self, interface: &str, function: &str, permission: &str) {
        if self.developer.load(Ordering::Relaxed) && self.spend() {
            tracing::warn!(
                target: "plugin",
                plugin = self.plugin,
                permission,
                "denied: {interface}#{function}"
            );
        }
    }
}

impl log::Host for State {
    fn write(&mut self, level: log::Level, message: String) {
        if !self.log.spend() {
            return;
        }
        let plugin = self.plugin.as_str();
        let line = &message[..message.floor_char_boundary(LOG_LINE_BYTES)];
        match level {
            log::Level::Trace => tracing::trace!(target: "plugin", plugin, "{line:?}"),
            log::Level::Debug => tracing::debug!(target: "plugin", plugin, "{line:?}"),
            log::Level::Info => tracing::info!(target: "plugin", plugin, "{line:?}"),
            log::Level::Warn => tracing::warn!(target: "plugin", plugin, "{line:?}"),
            log::Level::Error => tracing::error!(target: "plugin", plugin, "{line:?}"),
        }
    }
}
