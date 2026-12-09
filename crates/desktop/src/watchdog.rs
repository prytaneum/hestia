//! The shell's watch over a `Frame` page, which runs in the app's own web process and cannot be
//! stopped from inside it. While a page of a plugin is shown the app page says so (`frame_shown`)
//! and beats about once a second (`frame_beat`); a frozen page cannot beat, so a silence past
//! `LIMIT` while a page is shown restarts the web content and keeps the plugins for the reloaded
//! page to ask about once (`frame_hung`). No beat is expected while no page is shown.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, State};

use crate::frame::plain_plugin;
use crate::restart;

const LIMIT: Duration = Duration::from_secs(5);
const TICK: Duration = Duration::from_millis(500);
const SHOWN_MAX: usize = 16;

#[derive(Default)]
struct Watch {
    shown: Vec<String>,
    last: Option<Instant>,
    hung: Vec<String>,
}

impl Watch {
    fn show(&mut self, plugins: Vec<String>, now: Instant) {
        self.last = (!plugins.is_empty()).then_some(now);
        self.shown = plugins;
    }

    fn beat(&mut self, now: Instant) {
        if !self.shown.is_empty() {
            self.last = Some(now);
        }
    }

    fn silent(&mut self, now: Instant, limit: Duration) -> bool {
        let Some(last) = self.last else { return false };
        if self.shown.is_empty() || now.saturating_duration_since(last) < limit {
            return false;
        }
        self.hung = std::mem::take(&mut self.shown);
        self.last = None;
        true
    }
}

#[derive(Default)]
pub struct FrameWatch(Mutex<Watch>);

impl FrameWatch {
    fn with<T>(&self, act: impl FnOnce(&mut Watch) -> T) -> T {
        act(&mut self
            .0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()))
    }
}

#[tauri::command]
pub fn frame_shown(watch: State<'_, FrameWatch>, plugins: Vec<String>) {
    let mut plugins: Vec<String> = plugins.into_iter().filter(|id| plain_plugin(id)).collect();
    plugins.truncate(SHOWN_MAX);
    tracing::debug!(count = plugins.len(), "frame pages shown");
    watch.with(|inner| inner.show(plugins, Instant::now()));
}

#[tauri::command]
pub fn frame_beat(watch: State<'_, FrameWatch>) {
    watch.with(|inner| inner.beat(Instant::now()));
}

#[tauri::command]
pub fn frame_hung(watch: State<'_, FrameWatch>) -> Vec<String> {
    watch.with(|inner| std::mem::take(&mut inner.hung))
}

pub fn start(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(TICK).await;
            let watch = app.state::<FrameWatch>();
            if watch.with(|inner| inner.silent(Instant::now(), LIMIT)) {
                tracing::warn!("a frame page stopped answering; restarting the web content");
                restart::web_content(&app);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silence_past_the_limit_while_a_page_is_shown_recovers_and_otherwise_never() {
        let start = Instant::now();
        let at = |seconds: u64| start + Duration::from_secs(seconds);
        for (shown, beats, now, recover) in [
            (vec!["tour"], vec![], 4, false),
            (vec!["tour"], vec![], 5, true),
            (vec!["tour"], vec![3], 7, false),
            (vec!["tour"], vec![3], 8, true),
            (vec![], vec![], 3600, false),
            (vec![], vec![1], 3600, false),
        ] {
            let mut watch = Watch::default();
            watch.show(shown.iter().map(|id| (*id).to_owned()).collect(), at(0));
            for beat in beats {
                watch.beat(at(beat));
            }
            assert_eq!(watch.silent(at(now), LIMIT), recover, "{shown:?} {now}");
            assert_eq!(watch.hung.is_empty(), !recover);
            if recover {
                assert!(watch.shown.is_empty());
                assert!(!watch.silent(at(now + 60), LIMIT), "recovers once");
            }
        }
    }
}
