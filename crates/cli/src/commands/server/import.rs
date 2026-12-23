use std::num::{NonZeroU16, NonZeroU32};
use std::path::PathBuf;

use api::servers::ImportServer;
use clap::Args;
use client::{ClientError, Package};

use super::create::EULA_QUESTION;
use super::{created, start};
use crate::app::App;
use crate::ui::{confirm, parse_memory, usage_error};

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server import ~/minecraft/survival\n  \
                  hestia server import old-server.zip --name lobby --port 25570"
)]
pub struct Import {
    #[arg(help = "Folder the server starts from, or a .zip of it")]
    path: PathBuf,
    #[arg(long, help = "Name of the new server [default: the folder's name]")]
    name: Option<String>,
    #[arg(
        long,
        help = "Server software to run, one of those `hestia server software` lists [default: the one its files run]"
    )]
    software: Option<String>,
    #[arg(
        long,
        value_name = "VERSION",
        help = "Minecraft version to run [default: the one its files run]"
    )]
    game_version: Option<String>,
    #[arg(
        long,
        help = "Port players join on [default: the one in its files if it is free, or the next free one]"
    )]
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

pub async fn run(app: &App, args: Import) -> Result<(), ClientError> {
    if !args.eula {
        confirm(EULA_QUESTION, "--eula");
    }
    let client = app.client()?;
    let progress = app.output.progress();
    progress.stage("Reading files");
    let (files, found) = client.inspect(&args.path).await?;
    let software = match (args.software, &found.software, &found.replaces) {
        (Some(software), ..) => software,
        (None, Some(software), None) => software.clone(),
        (None, Some(software), Some(replaced)) => usage_error(format_args!(
            "{replaced} is not available, but {software} runs the same worlds and plugins: \
             choose it with --software {software}"
        )),
        (None, None, _) => usage_error(
            "cannot tell which software these files run: choose one of `hestia server software` \
             with --software",
        ),
    };
    let Some(game_version) = args.game_version.or(found.game_version) else {
        usage_error(
            "cannot tell which Minecraft version these files run: choose it with --game-version",
        );
    };
    let port = args.port.or_else(|| {
        let port = found.port.filter(|port| port.taken_by.is_none())?;
        NonZeroU16::new(port.port)
    });
    let Package { reader, size } = Package::open(&files.path).await?;
    let new = ImportServer {
        name: args.name.unwrap_or(files.name),
        software_version: found
            .software_version
            .filter(|_| found.software.as_ref() == Some(&software)),
        software,
        game_version,
        port,
        memory_max: args.memory,
        eula: true,
        root: files.root,
        size,
    };
    let sent = client.upload(&new, reader, move |sent| {
        if sent < size {
            progress.bytes("Uploading", sent, size);
        } else {
            progress.stage("Copying files");
        }
    });
    let server = sent.await?;
    created(app, &server)?;
    start::installed(app, &client, &server.id.to_string()).await
}
