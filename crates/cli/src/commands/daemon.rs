use std::process::exit;

use clap::{Subcommand, ValueEnum};
use client::{ClientError, LocalDaemon, LocalStatus};
use serde_json::json;

use crate::app::App;

const NOT_RUNNING_EXIT_CODE: i32 = 3;
const OUTDATED: &str = "It differs from this command line client, finish the upgrade with \
     `hestia daemon restart`; the servers keep running";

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
        }
        Ok(())
    }
}

fn describe(status: &LocalStatus) -> String {
    match status {
        LocalStatus::NotInstalled => "hestiad is not installed".to_owned(),
        LocalStatus::Stopped => "hestiad is stopped".to_owned(),
        LocalStatus::Running { version } => format!("hestiad {} is running", version.version),
    }
}
