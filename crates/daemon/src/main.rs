use std::process::ExitCode;

use clap::Parser;
use daemon::Args;
use tracing_subscriber::EnvFilter;

const LOG_ENV: &str = "HESTIA_LOG";
const DEFAULT_FILTER: &str = "info";

#[tokio::main]
async fn main() -> ExitCode {
    init_logging();
    match daemon::run(Args::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "hestiad failed");
            ExitCode::FAILURE
        }
    }
}

fn init_logging() {
    let filter =
        EnvFilter::try_from_env(LOG_ENV).unwrap_or_else(|_| EnvFilter::new(DEFAULT_FILTER));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();
}
