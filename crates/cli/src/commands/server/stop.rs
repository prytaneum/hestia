use api::servers::{KillServer, StopServer};
use clap::Args;
use client::ClientError;

use super::feed::Feed;
use super::is_over;
use crate::app::App;

#[derive(Debug, Args)]
pub struct Stop {
    #[arg(help = "Server name or id")]
    pub server: String,
    #[arg(long, help = "Kill the server without letting it save")]
    pub force: bool,
}

pub async fn run(app: &App, args: Stop) -> Result<(), ClientError> {
    let client = app.client()?;
    let server = args.server;
    let mut feed = Feed::open(&client, &server, 0).await?;
    feed.next().await?;
    let stopped = if args.force {
        client.send(&KillServer { server }, &()).await?
    } else {
        client.send(&StopServer { server }, &()).await?
    };
    app.output
        .note(format_args!("Stopping {}...", stopped.name));
    while !is_over(&feed.next().await?.status) {}
    app.output.note(format_args!("{} is stopped", stopped.name));
    Ok(())
}
