use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use proto::plugin::ConsoleLevel;

use super::Plugins;

const LINES_PER_SECOND: u32 = 20;
const LINE_BYTES: usize = 2048;
const WINDOW: Duration = Duration::from_secs(1);

struct Window {
    since: Instant,
    lines: u32,
    dropped: u64,
}

/// Counts a plugin's console lines per second; what a window drops is reported by the first line
/// of the next.
#[derive(Default)]
pub(super) struct Console {
    windows: Mutex<HashMap<String, Window>>,
}

impl Console {
    /// `Some(n)` when a line may be written, with the `n` the window before it dropped.
    fn admit(&self, plugin: &str, now: Instant) -> Option<u64> {
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        let window = windows.entry(plugin.to_owned()).or_insert(Window {
            since: now,
            lines: 0,
            dropped: 0,
        });
        let mut reported = 0;
        if now.duration_since(window.since) >= WINDOW {
            reported = std::mem::take(&mut window.dropped);
            window.since = now;
            window.lines = 0;
        }
        if window.lines >= LINES_PER_SECOND {
            window.dropped += 1;
            return None;
        }
        window.lines += 1;
        Some(reported)
    }
}

fn write(plugin: &str, level: ConsoleLevel, line: &str) {
    match level {
        ConsoleLevel::Debug => tracing::debug!(target: "plugin", plugin, "console: {line:?}"),
        ConsoleLevel::Info => tracing::info!(target: "plugin", plugin, "console: {line:?}"),
        ConsoleLevel::Warn => tracing::warn!(target: "plugin", plugin, "console: {line:?}"),
        ConsoleLevel::Error => tracing::error!(target: "plugin", plugin, "console: {line:?}"),
    }
}

impl Plugins {
    /// A line of a UI module's worker console, for the plugin log. Only in developer mode, only for
    /// an enabled plugin with a UI, at most 20 lines a second and 2 KiB a line.
    pub fn ui_console(&self, plugin: &str, level: ConsoleLevel, text: &str) {
        if !self.developer.load(Ordering::Relaxed) || self.enabled_ui(plugin).is_err() {
            return;
        }
        let Some(dropped) = self.console.admit(plugin, Instant::now()) else {
            return;
        };
        if dropped > 0 {
            write(
                plugin,
                ConsoleLevel::Warn,
                &format!("{dropped} console lines dropped"),
            );
        }
        write(plugin, level, &text[..text.floor_char_boundary(LINE_BYTES)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flood_is_dropped_and_counted_by_the_next_window() {
        let console = Console::default();
        let start = Instant::now();
        let admitted = (0..30).filter_map(|_| console.admit("plug", start)).count();
        assert_eq!(admitted, LINES_PER_SECOND as usize);
        assert_eq!(console.admit("other", start), Some(0));
        assert_eq!(console.admit("plug", start + WINDOW), Some(10));
        assert_eq!(console.admit("plug", start + WINDOW), Some(0));
    }
}
