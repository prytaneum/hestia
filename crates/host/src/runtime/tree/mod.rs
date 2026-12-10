#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub(super) use unix::{isolate, Tree};
#[cfg(windows)]
pub(super) use windows::{isolate, Tree};
