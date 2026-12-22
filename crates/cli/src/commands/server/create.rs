use std::num::NonZeroU32;

use api::servers::{CreateServer, NewServer};
use clap::Args;
use client::ClientError;

use super::split_args;
use crate::app::App;
use crate::ui::{confirm, parse_memory};

const EULA_QUESTION: &str = "Do you accept the Minecraft EULA (https://aka.ms/MinecraftEULA)?";

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server create survival --game-version 1.21.4")]
pub struct Create {
    #[arg(help = "Name of the new server")]
    name: String,
    #[arg(long, default_value = "vanilla", help = "Server software to run")]
    software: String,
    #[arg(long, value_name = "VERSION", help = "Minecraft version to run")]
    game_version: String,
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
        game_version: args.game_version,
        memory_max: args.memory,
        jvm_args: args.jvm_args.as_deref().map(split_args).unwrap_or_default(),
        eula: true,
    };
    let server = app.client()?.send(&CreateServer {}, &new).await?;
    app.output.show(&server, |server| server.id)?;
    app.output
        .note(format_args!("Created server {}", server.name));
    Ok(())
}
