use std::path::{Path, PathBuf};
use std::process::exit;

use clap::{Subcommand, ValueEnum};
use client::{ClientError, LocalBinary, LocalDaemon, LocalStatus};
use serde_json::json;

use crate::app::App;

const NOT_RUNNING_EXIT_CODE: i32 = 3;
const OUTDATED: &str = "It differs from this command line client, finish the upgrade with \
     `hestia daemon restart`; the servers keep running";

const NOT_INSTALLED: &str = "hestiad is not installed";

#[derive(Debug, Subcommand)]
pub enum DaemonCommand {
    #[command(about = "Show whether the daemon is running, exits with 3 if it is not")]
    Status,
    #[command(about = "Start the daemon")]
    Start,
    #[command(about = "Save and stop all servers, then stop the daemon")]
    Stop {
        #[arg(
            long,
            help = "Leave the servers running, the next daemon takes them over"
        )]
        keep_servers: bool,
    },
    #[command(about = "Restart the daemon and leave its servers running")]
    Restart,
    #[command(about = "Show or set whether the daemon starts at login")]
    Autostart {
        #[arg(help = "New state, omit to show the current one")]
        state: Option<Switch>,
    },
    #[command(about = "Show or set which hestiad binary is started")]
    Binary {
        #[arg(help = "Path of the hestiad to use, omit to show the current one")]
        path: Option<PathBuf>,
        #[arg(long, conflicts_with = "path", help = "Find the binary automatically")]
        reset: bool,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Switch {
    On,
    Off,
}

impl DaemonCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let daemon = LocalDaemon::new(&app.store);
        match self {
            Self::Status => {
                let status = daemon.status().await?;
                app.output.show(&status, describe)?;
                let LocalStatus::Running { version } = status else {
                    exit(NOT_RUNNING_EXIT_CODE);
                };
                if version.version != env!("CARGO_PKG_VERSION") {
                    app.output.note(OUTDATED);
                }
            }
            Self::Start => {
                let status = daemon.status().await?;
                if matches!(status, LocalStatus::Stopped) {
                    app.output.note("Starting hestiad...");
                }
                app.output.note(describe(&daemon.start().await?));
            }
            Self::Stop { keep_servers } => {
                let status = daemon.status().await?;
                if matches!(status, LocalStatus::Running { .. }) {
                    app.output.note("Stopping hestiad...");
                    if keep_servers {
                        daemon.detach().await?;
                    } else {
                        daemon.stop().await?;
                    }
                    app.output.note("hestiad is stopped");
                } else {
                    app.output.note(describe(&status));
                }
            }
            Self::Restart => {
                app.output.note("Restarting hestiad...");
                app.output.note(describe(&daemon.restart().await?));
            }
            Self::Autostart { state: None } => {
                let enabled = daemon.autostart()?;
                app.output.show(&json!({ "enabled": enabled }), |_| {
                    format!("autostart is {}", if enabled { "on" } else { "off" })
                })?;
            }
            Self::Autostart { state: Some(state) } => {
                let enabled = matches!(state, Switch::On);
                daemon.set_autostart(enabled)?;
                app.output.note(format_args!(
                    "autostart is {}",
                    if enabled { "on" } else { "off" }
                ));
            }
            Self::Binary { path, reset } => {
                if reset || path.is_some() {
                    daemon.set_binary(path.as_deref()).await?;
                }
                let binary = daemon.binary()?;
                app.output.show(&binary, |binary| {
                    binary
                        .as_ref()
                        .map_or_else(|| NOT_INSTALLED.to_owned(), locate)
                })?;
                if let Some(binary) = binary
                    && let LocalStatus::Running { version } = daemon.status().await?
                    && let Some(running) = version.executable
                    && running != binary.path
                {
                    app.output.note(outdated_binary(&running));
                }
            }
        }
        Ok(())
    }
}

fn locate(binary: &LocalBinary) -> String {
    let origin = match (binary.custom, binary.missing) {
        (true, true) => "custom, not found",
        (true, false) => "custom",
        (false, _) => "found automatically",
    };
    format!("{} ({origin})", binary.path.display())
}

fn outdated_binary(running: &Path) -> String {
    format!(
        "The running daemon is {}, switch with `hestia daemon restart`; the servers keep running",
        running.display()
    )
}

fn describe(status: &LocalStatus) -> String {
    match status {
        LocalStatus::NotInstalled => NOT_INSTALLED.to_owned(),
        LocalStatus::Stopped => "hestiad is stopped".to_owned(),
        LocalStatus::Running { version } => format!("hestiad {} is running", version.version),
    }
}
