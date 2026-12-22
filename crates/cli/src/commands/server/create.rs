use std::num::{NonZeroU16, NonZeroU32};

use api::servers::{CreateServer, NewServer};
use clap::Args;
use client::ClientError;

use super::{game_port, parse_port, split_args, start};
use crate::app::App;
use crate::ui::{confirm, parse_memory};

const EULA_QUESTION: &str = "Do you accept the Minecraft EULA (https://aka.ms/MinecraftEULA)?";

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server create survival --game-version 1.21.4\n  \
                  hestia server create modded --software fabric --game-version 1.21.8"
)]
pub struct Create {
    #[arg(help = "Name of the new server")]
    name: String,
    #[arg(
        long,
        default_value = "vanilla",
        help = "Server software to run: vanilla, fabric, quilt, forge, neoforge, paper, folia or purpur"
    )]
    software: String,
    #[arg(
        long,
        value_name = "VERSION",
        help = "Version of the server software [default: the recommended one]"
    )]
    software_version: Option<String>,
    #[arg(long, value_name = "VERSION", help = "Minecraft version to run")]
    game_version: String,
    #[arg(
        long = "port",
        value_name = "[NAME=]PORT",
        value_parser = parse_port,
        help = "Port players join on, or a named one such as rcon=25580 [default: the next free ones]"
    )]
    ports: Vec<(String, NonZeroU16)>,
    #[arg(
        long,
        value_name = "SIZE",
        value_parser = parse_memory,
        help = "Most memory the server may use, such as 4G or 512M [default: 2G]"
    )]
    memory: Option<NonZeroU32>,
    #[arg(
        long,
        value_name = "FLAGS",
        allow_hyphen_values = true,
        help = "Extra Java flags, separated by spaces"
    )]
    jvm_args: Option<String>,
    #[arg(
        long,
        help = "Accept the Minecraft EULA (https://aka.ms/MinecraftEULA) without being asked"
    )]
    eula: bool,
}

pub async fn run(app: &App, args: Create) -> Result<(), ClientError> {
    if !args.eula {
        confirm(EULA_QUESTION, "--eula");
    }
    let new = NewServer {
        name: args.name,
        software: args.software,
        software_version: args.software_version,
        game_version: args.game_version,
        ports: args.ports.into_iter().collect(),
        memory_max: args.memory,
        jvm_args: args.jvm_args.as_deref().map(split_args).unwrap_or_default(),
        eula: true,
    };
    let server = app.client()?.send(&CreateServer {}, &new).await?;
    app.output.show(&server, |server| server.id)?;
    app.output.note(format_args!(
        "Created server {} on port {}",
        server.name,
        game_port(&server)
    ));
    start::install(app, server.id.to_string()).await
}
