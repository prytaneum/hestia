use std::time::Duration;

use api::servers::{Command, GetLogs, SendCommand};
use clap::Args;
use client::ClientError;

use crate::app::App;
use crate::ui::log_line;

const REPLY_WAIT: Duration = Duration::from_millis(500);

#[derive(Debug, Args)]
#[command(
    after_help = "Prints what the server logs right after the command.\n\n\
                  Example:\n  hestia server exec survival say Restarting in 5 minutes"
)]
pub struct Exec {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(
        required = true,
        trailing_var_arg = true,
        allow_hyphen_values = true,
        help = "Minecraft command to run"
    )]
    command: Vec<String>,
}

pub async fn run(app: &App, args: Exec) -> Result<(), ClientError> {
    let client = app.client()?;
    let server = args.server;
    let command = Command {
        command: args.command.join(" "),
    };
    let route = SendCommand {
        server: server.clone(),
    };
    let sent = client.send(&route, &command).await?;
    tokio::time::sleep(REPLY_WAIT).await;
    let route = GetLogs {
        server,
        after: Some(sent.next),
        ..GetLogs::default()
    };
    for line in &client.send(&route, &()).await?.lines {
        app.output.line(line, log_line)?;
    }
    Ok(())
}
