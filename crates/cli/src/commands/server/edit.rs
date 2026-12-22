use api::servers::{ServerUpdate, UpdateServer};
use clap::Args;
use client::ClientError;

use super::describe;
use crate::app::App;

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server edit survival --name creative --game-version 1.21.5"
)]
pub struct Edit {
    #[arg(help = "Server name or id")]
    server: String,
    #[command(flatten)]
    changes: Changes,
}

#[derive(Debug, Args)]
#[group(required = true, multiple = true)]
struct Changes {
    #[arg(long, help = "New name")]
    name: Option<String>,
    #[arg(long, value_name = "VERSION", help = "New Minecraft version")]
    game_version: Option<String>,
}

pub async fn run(app: &App, args: Edit) -> Result<(), ClientError> {
    let update = ServerUpdate {
        name: args.changes.name,
        game_version: args.changes.game_version,
    };
    let route = UpdateServer {
        server: args.server,
    };
    let server = app.client()?.send(&route, &update).await?;
    app.output.show(&server, describe)
}
