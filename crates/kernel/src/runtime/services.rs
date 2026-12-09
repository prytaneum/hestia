use std::future::Future;
use std::path::PathBuf;
use std::pin::Pin;

pub use super::bindings::hestia::kernel::badge::Badge;
pub use super::bindings::hestia::kernel::notify::Level as NoticeLevel;
use super::error::GuestError;

pub type Answer<'a> = Pin<Box<dyn Future<Output = bool> + Send + 'a>>;
pub type Marked<'a> = Pin<Box<dyn Future<Output = Result<(), GuestError>> + Send + 'a>>;

/// The defaults provide nothing: no files (`settings` answers `unsupported`), no catalogue (a
/// key reads as itself), and nobody watching. Notices and progress are best effort; `confirm`
/// and `open_url` say whether anyone saw them.
pub trait Services: Send + Sync {
    /// Mounted as the plugin's `/data`.
    fn data_dir(&self, _plugin: &str) -> Option<PathBuf> {
        None
    }

    /// Outside `/data`, so the plugin never sees or links to settings and secrets.
    fn state_dir(&self, _plugin: &str) -> Option<PathBuf> {
        None
    }

    fn message(&self, _plugin: &str, _locale: Option<&str>, _key: &str) -> Option<String> {
        None
    }

    /// `job` (here and in `confirm` and `open_url`) routes what the call shows to the front-end
    /// that started it.
    fn notify(&self, _plugin: &str, _job: Option<&str>, _level: NoticeLevel, _message: &str) {}

    /// `false` when there is nobody to ask or they declined. The sandbox bounds the wait.
    fn confirm<'a>(
        &'a self,
        _plugin: &'a str,
        _job: Option<&'a str>,
        _message: &'a str,
    ) -> Answer<'a> {
        Box::pin(async { false })
    }

    /// `url` is already vetted. `false` when there is nobody to show it to.
    fn open_url(&self, _plugin: &str, _job: Option<&str>, _url: &str) -> bool {
        false
    }

    /// `invalid` for a page the plugin does not declare as a `nav` page.
    fn set_badge<'a>(
        &'a self,
        _plugin: &'a str,
        _page: &'a str,
        _badge: Option<Badge>,
    ) -> Marked<'a> {
        Box::pin(async { Err(GuestError::Unsupported) })
    }

    /// The host checks the command is one the plugin declared; the sandbox has already spent
    /// the wake-up.
    fn start_job(&self, _plugin: &str, _command: &str, _args: &str) -> Result<String, GuestError> {
        Err(GuestError::Unsupported)
    }

    fn progress(&self, _plugin: &str, _job: &str, _current: u64, _total: u64, _message: &str) {}
}

pub(super) struct Unavailable;

impl Services for Unavailable {}
