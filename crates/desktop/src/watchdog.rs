//! The shell's watch over a `Frame` page, which runs in the app's own web process and cannot be
//! stopped from inside it. While a page of a plugin is shown the app page says so (`frame_shown`)
//! and beats about once a second (`frame_beat`); a frozen page cannot beat, so a silence past
//! `LIMIT` while a page is shown restarts the web content and keeps the plugins for the reloaded
//! page to ask about once (`frame_hung`). No beat is expected while no page is shown.
//!
//! A hidden page is throttled by the webview and beats late or never, so the page says when its
//! document is hidden (`frame_visible`) and no beat is expected until it is visible again or the
//! window gains focus; a page that froze while hidden then has `LIMIT` from the focus to beat. A
//! gap between two ticks of the shell's own timer longer than `LIMIT` means the process or the
//! machine was suspended, and starts the silence afresh.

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
    hidden: bool,
    last: Option<Instant>,
    ticked: Option<Instant>,
    hung: Vec<String>,
}

impl Watch {
    fn expecting(&self) -> bool {
        !self.shown.is_empty() && !self.hidden
    }

    fn grace(&mut self, now: Instant) {
        self.last = self.expecting().then_some(now);
    }

    fn show(&mut self, plugins: Vec<String>, now: Instant) {
        self.shown = plugins;
        self.grace(now);
    }

    fn beat(&mut self, now: Instant) {
        if self.expecting() {
            self.last = Some(now);
        }
    }

    fn visible(&mut self, visible: bool, now: Instant) {
        self.hidden = !visible;
        self.grace(now);
    }

    fn focused(&mut self, now: Instant) {
        self.hidden = false;
        self.grace(now);
    }

    fn silent(&mut self, now: Instant, limit: Duration) -> bool {
        let suspended = self
            .ticked
            .replace(now)
            .is_some_and(|before| now.saturating_duration_since(before) > limit);
        if suspended {
            self.grace(now);
            return false;
        }
        let Some(last) = self.last else { return false };
        if !self.expecting() || now.saturating_duration_since(last) < limit {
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
pub fn frame_visible(watch: State<'_, FrameWatch>, visible: bool) {
    tracing::debug!(visible, "frame page visibility");
    watch.with(|inner| inner.visible(visible, Instant::now()));
}

#[tauri::command]
pub fn frame_beat(watch: State<'_, FrameWatch>) {
    watch.with(|inner| inner.beat(Instant::now()));
}

#[tauri::command]
pub fn frame_hung(watch: State<'_, FrameWatch>) -> Vec<String> {
    watch.with(|inner| std::mem::take(&mut inner.hung))
}

pub fn window_focused(app: &AppHandle) {
    app.state::<FrameWatch>()
        .with(|inner| inner.focused(Instant::now()));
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

    #[derive(Clone, Copy)]
    enum Event {
        Show,
        Hide,
        Visible,
        Focus,
        Beat,
    }

    fn recovery(events: &[(u64, Event)], ticks: impl IntoIterator<Item = u64>) -> Option<u64> {
        let start = Instant::now();
        let at = |seconds: u64| start + Duration::from_secs(seconds);
        let mut watch = Watch::default();
        let mut pending = events.iter().peekable();
        for tick in ticks {
            while let Some((_, event)) = pending.next_if(|(when, _)| *when <= tick) {
                let now = at(tick);
                match event {
                    Event::Show => watch.show(vec!["tour".to_owned()], now),
                    Event::Hide => watch.visible(false, now),
                    Event::Visible => watch.visible(true, now),
                    Event::Focus => watch.focused(now),
                    Event::Beat => watch.beat(now),
                }
            }
            if watch.silent(at(tick), LIMIT) {
                assert_eq!(watch.hung, ["tour"]);
                assert!(!watch.silent(at(tick + 1), LIMIT), "recovers once");
                return Some(tick);
            }
        }
        None
    }

    #[test]
    fn a_silence_past_the_limit_while_a_visible_page_is_shown_recovers_and_otherwise_never() {
        use Event::*;
        let beats = |from: u64, to: u64| (from..=to).map(|second| (second, Beat));
        let hidden_then_focused_and_beating: Vec<_> = [(0, Show), (1, Hide), (100, Focus)]
            .into_iter()
            .chain(beats(101, 200))
            .collect();
        let steady: Vec<_> = [(0, Show)].into_iter().chain(beats(1, 600)).collect();
        for (case, events, ticks, recovered_at) in [
            (
                "silent for less than the limit",
                vec![(0, Show)],
                (0..=4).collect::<Vec<_>>(),
                None,
            ),
            (
                "silent for the limit",
                vec![(0, Show)],
                (0..=10).collect(),
                Some(5),
            ),
            ("beating", steady, (0..=600).collect(), None),
            ("nothing shown", vec![], (0..=3600).collect(), None),
            (
                "hidden, however long",
                vec![(0, Show), (1, Hide)],
                (0..=3600).collect(),
                None,
            ),
            (
                "hidden, then focused with no beat",
                vec![(0, Show), (1, Hide), (100, Focus)],
                (0..=200).collect(),
                Some(105),
            ),
            (
                "hidden, focused, then beating",
                hidden_then_focused_and_beating,
                (0..=200).collect(),
                None,
            ),
            (
                "hidden, then reported visible with no beat",
                vec![(0, Show), (1, Hide), (50, Visible)],
                (0..=100).collect(),
                Some(55),
            ),
            (
                "a beat while hidden does not resume the watch",
                vec![(0, Show), (1, Hide), (30, Beat)],
                (0..=100).collect(),
                None,
            ),
            (
                "a gap between ticks past the limit",
                vec![(0, Show)],
                vec![0, 1, 2, 100],
                None,
            ),
            (
                "a gap between ticks, then silence",
                vec![(0, Show)],
                vec![0, 1, 2, 100, 101, 102, 103, 104, 105],
                Some(105),
            ),
        ] {
            assert_eq!(recovery(&events, ticks), recovered_at, "{case}");
        }
    }
}
