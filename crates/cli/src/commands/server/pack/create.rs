use std::num::{NonZeroU16, NonZeroU32};

use api::packs::{CreateFromPack, CreateFromPackFile, NewPackServer};
use clap::Args;
use client::ClientError;

use super::Source;
use crate::app::App;
use crate::commands::server::create::EULA_QUESTION;
use crate::commands::server::transfer::upload;
use crate::commands::server::{created, start};
use crate::ui::{confirm, parse_memory};

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server pack create modded cobblemon-fabric --memory 6G\n  \
                  hestia server pack create modded ./my-pack.mrpack"
)]
pub struct Create {
    #[arg(help = "Name of the new server")]
    name: String,
    #[command(flatten)]
    source: Source,
    #[arg(long, help = "Port players join on [default: the next free one]")]
    port: Option<NonZeroU16>,
    #[arg(
        long,
        value_name = "SIZE",
        value_parser = parse_memory,
        help = "Most memory the server may use, such as 4G or 512M [default: 2G]"
    )]
    memory: Option<NonZeroU32>,
    #[arg(
        long,
        help = "Accept the Minecraft EULA (https://aka.ms/MinecraftEULA) without being asked"
    )]
    eula: bool,
}

pub async fn run(app: &App, args: Create) -> Result<(), ClientError> {
    let file = args.source.file().map(ToOwned::to_owned);
    if !args.eula {
        confirm(EULA_QUESTION, "--eula");
    }
    let client = app.client()?;
    let server = if let Some(path) = file {
        upload(app, &client, &path, |_| CreateFromPackFile {
            name: args.name,
            port: args.port,
            memory_max: args.memory,
            eula: true,
        })
        .await?
    } else {
        let new = NewPackServer {
            pack: args.source.request(),
            name: args.name,
            port: args.port,
            memory_max: args.memory,
            eula: true,
        };
        let progress = app.output.progress();
        progress.stage("Reading the modpack");
        client.send(&CreateFromPack {}, &new).await?
    };
    created(app, &server)?;
    start::installed(app, &client, &server.id.to_string()).await
}
