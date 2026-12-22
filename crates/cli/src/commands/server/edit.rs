use std::num::{NonZeroU16, NonZeroU32};

use api::servers::{ServerUpdate, UpdateServer};
use clap::Args;
use client::ClientError;

use super::{describe, is_over, parse_port, split_args};
use crate::app::App;
use crate::ui::parse_memory;

const APPLY_NOTE: &str = "The server is running, launch changes apply the next time it starts";

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server edit survival --name creative --game-version 1.21.5\n  \
                  hestia server edit survival --memory 6G --jvm-args \"-Xms6G -XX:+UseZGC\""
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
    #[arg(
        long,
        value_name = "VERSION",
        help = "New Minecraft version, with its recommended software version unless one is given"
    )]
    game_version: Option<String>,
    #[arg(
        long,
        value_name = "VERSION",
        help = "New version of the server software"
    )]
    software_version: Option<String>,
    #[arg(
        long = "port",
        value_name = "[NAME=]PORT",
        value_parser = parse_port,
        help = "New port players join on, or a named one such as rcon=25580"
    )]
    ports: Vec<(String, NonZeroU16)>,
    #[arg(
        long,
        value_name = "SIZE",
        value_parser = parse_memory,
        help = "Most memory the server may use, such as 4G or 512M"
    )]
    memory: Option<NonZeroU32>,
    #[arg(
        long,
        value_name = "FLAGS",
        allow_hyphen_values = true,
        help = "Extra Java flags, separated by spaces, empty to remove them"
    )]
    jvm_args: Option<String>,
}

pub async fn run(app: &App, args: Edit) -> Result<(), ClientError> {
    let relaunch = args.changes.game_version.is_some()
        || args.changes.software_version.is_some()
        || !args.changes.ports.is_empty()
        || args.changes.memory.is_some()
        || args.changes.jvm_args.is_some();
    let update = ServerUpdate {
        name: args.changes.name,
        game_version: args.changes.game_version,
        software_version: args.changes.software_version,
        ports: args.changes.ports.into_iter().collect(),
        memory_max: args.changes.memory,
        jvm_args: args.changes.jvm_args.as_deref().map(split_args),
    };
    let route = UpdateServer {
        server: args.server,
    };
    let server = app.client()?.send(&route, &update).await?;
    app.output.show(&server, describe)?;
    if relaunch && !is_over(&server.status) {
        app.output.note(APPLY_NOTE);
    }
    Ok(())
}
