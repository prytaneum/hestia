use std::path::Path;

use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::format::FmtSpan;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

use super::plain_fields::PlainFields;

pub const LOG_ENV: &str = "HESTIA_LOG";
const FILE_PREFIX: &str = "hestia";
const FILE_SUFFIX: &str = "log";
const MAX_FILES: usize = 7;

#[cfg(debug_assertions)]
const DEFAULT_FILTER: &str = "warn,hestia_lib=debug,common=debug,db=debug,minecraft=debug,storage=debug,webview=debug,discord_rich_presence=error";
#[cfg(not(debug_assertions))]
const DEFAULT_FILTER: &str = "warn,hestia_lib=info,common=info,db=info,minecraft=info,storage=info,webview=info,discord_rich_presence=error";

pub fn init(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(dir)?;
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(FILE_PREFIX)
        .filename_suffix(FILE_SUFFIX)
        .max_log_files(MAX_FILES)
        .build(dir)?;

    let filter_error = std::env::var(LOG_ENV)
        .ok()
        .and_then(|value| EnvFilter::try_new(value).err());
    let filter =
        EnvFilter::try_from_env(LOG_ENV).unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));

    tracing_subscriber::registry()
        .with(filter)
        .with(
            fmt::layer()
                .with_writer(std::io::stderr)
                .with_span_events(FmtSpan::CLOSE),
        )
        .with(
            fmt::layer()
                .with_writer(file)
                .with_ansi(false)
                .fmt_fields(PlainFields::default())
                .with_thread_names(true)
                .with_span_events(FmtSpan::CLOSE),
        )
        .try_init()?;

    if let Some(error) = filter_error {
        tracing::warn!(%error, "invalid {LOG_ENV}, using default filter");
    }
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
        pid = std::process::id(),
        dir = %dir.display(),
        "logging started"
    );
    Ok(())
}
