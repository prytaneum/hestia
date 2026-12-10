use std::sync::atomic::AtomicBool;
use std::sync::Arc;

pub use crate::runtime::bindings::exports::hestia::kernel::on_job_done::Outcome as JobOutcome;
use crate::runtime::bindings::hestia::kernel::jobs;
use crate::runtime::bindings::hestia::kernel::types::PluginError;
use crate::runtime::state::{Call, State};

#[derive(Default)]
pub struct Invocation {
    /// Only a call a person asked for may ask them to confirm.
    pub person: bool,
    pub job: Option<String>,
    /// Raised when the user cancels the job; the plugin sees it through `progress.cancelled`.
    pub cancelled: Arc<AtomicBool>,
    pub locale: Option<String>,
}

impl Invocation {
    pub(in crate::runtime) fn into_call(self) -> Call {
        Call {
            person: self.person,
            job: self.job,
            cancelled: self.cancelled,
            locale: self.locale,
            ..Call::default()
        }
    }
}

impl jobs::Host for State {
    fn start(&mut self, command: String, args: String) -> Result<String, PluginError> {
        if !self.shared.wakeups.spend(&self.plugin) {
            return Err(PluginError::Busy);
        }
        self.shared
            .services
            .start_job(&self.plugin, &command, &args)
    }
}
