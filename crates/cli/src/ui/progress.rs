use std::fmt::Display;
use std::time::Duration;

use indicatif::{ProgressBar, ProgressFinish, ProgressStyle};

use super::Output;

const TICK: Duration = Duration::from_millis(100);
const SPINNER: &str = "{spinner} {msg}";
const BYTES: &str = "{spinner} {msg} {bytes}";
const BAR: &str = "{spinner} {msg} [{bar:30}] {bytes}/{total_bytes}";

#[derive(Clone)]
pub struct Progress {
    output: Output,
    bar: ProgressBar,
}

impl Progress {
    pub(super) fn new(output: Output, visible: bool) -> Self {
        let bar = if visible {
            ProgressBar::new_spinner().with_finish(ProgressFinish::AndClear)
        } else {
            ProgressBar::hidden()
        };
        Self { output, bar }
    }

    pub fn stage(&self, label: &'static str) {
        self.show(SPINNER, label);
    }

    pub fn bytes(&self, label: &'static str, done: u64, total: u64) {
        self.bar.set_position(done);
        if total == 0 {
            self.show(BYTES, label);
        } else {
            self.bar.set_length(total.max(done));
            self.show(BAR, label);
        }
    }

    pub fn note(&self, message: impl Display) {
        self.bar.suspend(|| self.output.note(message));
    }

    fn show(&self, template: &str, label: &'static str) {
        if let Ok(style) = ProgressStyle::with_template(template) {
            self.bar.set_style(style);
        }
        self.bar.set_message(label);
        self.bar.enable_steady_tick(TICK);
    }
}
