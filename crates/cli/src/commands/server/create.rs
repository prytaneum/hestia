use api::servers::{CreateServer, NewServer};
use clap::Args;
use client::ClientError;

use crate::app::App;

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server create survival --game-version 1.21.4")]
pub struct Create {
    #[arg(help = "Name of the new server")]
    name: String,
    #[arg(long, default_value = "vanilla", help = "Server software to run")]
    software: String,
    #[arg(long, value_name = "VERSION", help = "Minecraft version to run")]
    game_version: String,
}

pub async fn run(app: &App, args: Create) -> Result<(), ClientError> {
    let new = NewServer {
        name: args.name,
        software: args.software,
        game_version: args.game_version,
    };
    let server = app.client()?.send(&CreateServer {}, &new).await?;
    app.output.show(&server, |server| server.id)?;
    app.output
        .note(format_args!("Created server {}", server.name));
    Ok(())
}
