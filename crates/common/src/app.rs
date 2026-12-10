//! Application identity, the one source every binary reads.

pub const NAME: &str = "Hestia";
pub const ID: &str = "org.prytaneum.hestia";
/// Must differ from [`ID`]: on Linux a shared GApplication id makes the second of tray and
/// desktop a remote instance that never shows.
pub const TRAY_ID: &str = "org.prytaneum.hestia.tray";
/// Relaunches the desktop shell only to close the running one, through single-instance.
pub const DESKTOP_QUIT_ARG: &str = "--quit";
/// The desktop shell starts the daemon and exits. An AppImage's login entry needs this, the
/// shell being the image's only entry point.
pub const DESKTOP_DAEMON_ARG: &str = "--daemon";
/// The named-pipe namespace Hestia's own pipes live in; plugins are never granted a name under it.
pub const PIPE_NAMESPACE: &str = r"\\.\pipe\hestia-";
pub const VENDOR: &str = "prytaneum";
/// The release channel this build was shipped on, stamped at compile time.
pub const CHANNEL: &str = match option_env!("HESTIA_CHANNEL") {
    Some(channel) => channel,
    None => "dev",
};
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(windows)]
pub const DESKTOP_BIN: &[&str] = &["Hestia.exe", "hestia-desktop.exe"];
#[cfg(not(windows))]
pub const DESKTOP_BIN: &[&str] = &["hestia-desktop"];

#[cfg(windows)]
pub const TRAY_BIN: &[&str] = &["Hestia Tray.exe", "hestia-tray.exe"];
#[cfg(not(windows))]
pub const TRAY_BIN: &[&str] = &["hestia-tray"];

#[cfg(windows)]
pub const CLI_BIN: &[&str] = &["hestia.exe"];
#[cfg(not(windows))]
pub const CLI_BIN: &[&str] = &["hestia"];

#[cfg(windows)]
pub const DAEMON_BIN: &[&str] = &["hestiad.exe"];
#[cfg(not(windows))]
pub const DAEMON_BIN: &[&str] = &["hestiad"];

/// The agent of every outbound HTTP request. PaperMC and Modrinth ask for a contact here; add
/// one only once Hestia has a real one.
pub fn user_agent() -> String {
    format!("{NAME}/{VERSION}")
}

#[cfg(debug_assertions)]
pub const VERSION_LABEL: &str = concat!(env!("CARGO_PKG_VERSION"), "-debug");
#[cfg(not(debug_assertions))]
pub const VERSION_LABEL: &str = env!("CARGO_PKG_VERSION");
