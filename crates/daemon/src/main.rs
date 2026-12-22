#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::ExitCode;

use clap::Parser;
use daemon::{Args, Command, Exit};

const DAEMON_LOG: &str = "hestiad";
const SHIM_LOG: &str = "shim";
const RELOAD_EXIT_CODE: u8 = 75;

#[tokio::main]
async fn main() -> ExitCode {
    let args = Args::parse();
    let log_dir = daemon::log_dir().ok();
    if let Some(Command::Shim) = args.command {
        daemon::init_logging(log_dir.as_deref(), SHIM_LOG);
        return match daemon::shim().await {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                tracing::error!(%error, "shim failed");
                ExitCode::FAILURE
            }
        };
    }
    daemon::init_logging(log_dir.as_deref(), DAEMON_LOG);
    match daemon::run(args).await {
        Ok(Exit::Reload) => ExitCode::from(RELOAD_EXIT_CODE),
        Ok(Exit::Stop | Exit::Detach) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!(%error, "hestiad failed");
            ExitCode::FAILURE
        }
    }
}
