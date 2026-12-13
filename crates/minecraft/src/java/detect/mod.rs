mod candidates;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
mod scan;
#[cfg(windows)]
mod windows;

pub(crate) use scan::scan;
