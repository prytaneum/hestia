use std::io::IsTerminal;
use std::path::Path;

use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;

const LOG_ENV: &str = "HESTIA_LOG";
const DEFAULT_FILTER: &str = "info";
const FILE_PREFIX: &str = "hestiad";
const FILE_SUFFIX: &str = "log";
const MAX_FILES: usize = 7;

pub fn init(log_dir: Option<&Path>) {
    let filter =
        EnvFilter::try_from_env(LOG_ENV).unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));
    let builder = tracing_subscriber::fmt().with_env_filter(filter);
    let attended = std::io::stderr().is_terminal() || journal_attached();
    let file = log_dir.filter(|_| !attended).and_then(|dir| {
        std::fs::create_dir_all(dir).ok()?;
        RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix(FILE_PREFIX)
            .filename_suffix(FILE_SUFFIX)
            .max_log_files(MAX_FILES)
            .build(dir)
            .ok()
    });
    match file {
        Some(file) => builder.with_ansi(false).with_writer(file).init(),
        None => builder.with_writer(std::io::stderr).init(),
    }
}

#[cfg(unix)]
fn journal_attached() -> bool {
    use std::os::unix::fs::MetadataExt;

    const JOURNAL_ENV: &str = "JOURNAL_STREAM";
    let Some(stream) = std::env::var(JOURNAL_ENV).ok() else {
        return false;
    };
    let Ok(stderr) = std::fs::metadata("/proc/self/fd/2") else {
        return false;
    };
    stream == format!("{}:{}", stderr.dev(), stderr.ino())
}

#[cfg(not(unix))]
fn journal_attached() -> bool {
    false
}
