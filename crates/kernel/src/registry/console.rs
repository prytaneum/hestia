use std::collections::HashMap;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, PoisonError};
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

#[derive(Default)]
pub(super) struct Console {
    windows: Mutex<HashMap<String, Window>>,
}

impl Console {
    fn admit(&self, plugin: &str, now: Instant) -> Result<u64, bool> {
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
            return Err(window.dropped == 1);
        }
        window.lines += 1;
        Ok(reported)
    }

    fn take_dropped(&self, plugin: &str) -> u64 {
        let mut windows = self.windows.lock().unwrap_or_else(PoisonError::into_inner);
        windows
            .get_mut(plugin)
            .map_or(0, |window| std::mem::take(&mut window.dropped))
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

fn write_dropped(plugin: &str, dropped: u64) {
    write(
        plugin,
        ConsoleLevel::Warn,
        &format!("{dropped} console lines dropped"),
    );
}

impl Plugins {
    /// A line of a UI module's worker console, for the plugin log. Only in developer mode, only for
    /// an enabled plugin with a UI, at most 20 lines a second and 2 KiB a line. The lines a window
    /// drops are counted in one line written by the next admitted line or, failing one, when the
    /// window ends.
    pub fn ui_console(&self, plugin: &str, level: ConsoleLevel, text: &str) {
        if !self.developer.load(Ordering::Relaxed) || self.enabled_ui(plugin).is_err() {
            return;
        }
        match self.console.admit(plugin, Instant::now()) {
            Err(true) => self.flush_dropped_later(plugin),
            Err(false) => {}
            Ok(dropped) => {
                if dropped > 0 {
                    write_dropped(plugin, dropped);
                }
                write(plugin, level, &text[..text.floor_char_boundary(LINE_BYTES)]);
            }
        }
    }

    fn flush_dropped_later(&self, plugin: &str) {
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let console = Arc::clone(&self.console);
        let plugin = plugin.to_owned();
        runtime.spawn(async move {
            tokio::time::sleep(WINDOW).await;
            let dropped = console.take_dropped(&plugin);
            if dropped > 0 {
                write_dropped(&plugin, dropped);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flood_is_dropped_and_counted_by_the_next_window_or_the_flush() {
        let console = Console::default();
        let start = Instant::now();
        let outcomes: Vec<_> = (0..30).map(|_| console.admit("plug", start)).collect();
        assert_eq!(outcomes.iter().filter(|o| o.is_ok()).count(), 20);
        assert_eq!(outcomes[20], Err(true));
        assert_eq!(outcomes[21], Err(false));
        assert_eq!(console.admit("other", start), Ok(0));
        assert_eq!(console.admit("plug", start + WINDOW), Ok(10));
        assert_eq!(console.admit("plug", start + WINDOW), Ok(0));
        for _ in 0..22 {
            let _ = console.admit("plug", start + WINDOW);
        }
        assert_eq!(console.take_dropped("plug"), 4);
        assert_eq!(console.take_dropped("plug"), 0);
    }
}
