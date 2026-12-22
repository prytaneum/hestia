use clap::{Subcommand, ValueEnum};
use client::{ClientError, LocalDaemon, LocalStatus};
use serde_json::json;

use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum DaemonCommand {
    #[command(about = "Show whether the daemon is running")]
    Status,
    #[command(about = "Start the daemon")]
    Start,
    #[command(about = "Stop the daemon")]
    Stop,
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
            Self::Status => app.output.show(&daemon.status().await?, describe)?,
            Self::Start => {
                let status = daemon.status().await?;
                if matches!(status, LocalStatus::Stopped) {
                    app.output.note("Starting hestiad...");
                }
                app.output.note(describe(&daemon.start().await?));
            }
            Self::Stop => {
                let status = daemon.status().await?;
                if matches!(status, LocalStatus::Running { .. }) {
                    app.output.note("Stopping hestiad...");
                    daemon.stop().await?;
                    app.output.note("hestiad is stopped");
                } else {
                    app.output.note(describe(&status));
                }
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
