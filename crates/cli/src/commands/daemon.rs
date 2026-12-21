use client::{ClientError, ContextStore, LocalDaemon, LocalStatus};

use crate::args::{DaemonCommand, Switch};

pub async fn daemon(store: &ContextStore, command: DaemonCommand) -> Result<(), ClientError> {
    let daemon = LocalDaemon::new(store);
    match command {
        DaemonCommand::Start => {
            if let LocalStatus::Running { version } = daemon.start().await? {
                println!("hestiad {} is running", version.version);
            }
        }
        DaemonCommand::Stop => {
            if daemon.stop().await? {
                println!("hestiad stopped");
            } else {
                println!("hestiad is not running");
            }
        }
        DaemonCommand::Autostart { state: None } => {
            let state = if daemon.autostart()? { "on" } else { "off" };
            println!("autostart is {state}");
        }
        DaemonCommand::Autostart { state: Some(state) } => {
            daemon.set_autostart(matches!(state, Switch::On))?;
        }
    }
    Ok(())
}
