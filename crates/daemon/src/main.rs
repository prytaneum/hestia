#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use clap::Parser;
use daemon::Args;

#[tokio::main]
async fn main() -> ExitCode {
    let args = Args::parse();
    daemon::init_logging(daemon::log_dir().ok().as_deref());
    match daemon::run(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "hestiad failed");
            ExitCode::FAILURE
        }
    }
}
