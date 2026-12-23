use std::num::{NonZeroU16, NonZeroU32};

use api::content::{CheckContent, CheckedContent, Compatibility};
use api::servers::{Server, ServerUpdate, UpdateServer};
use clap::Args;
use client::{Client, ClientError};

use super::backup::create;
use super::{describe, is_over, parse_port, split_args};
use crate::app::App;
use crate::ui::parse_memory;

const APPLY_NOTE: &str = "The server is running, launch changes apply the next time it starts";

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server edit survival --game-version 1.21.5 --backup\n  \
                  hestia server edit survival --memory 6G --jvm-args \"-Xms6G -XX:+UseZGC\""
)]
pub struct Edit {
    #[arg(help = "Server name or id")]
    server: String,
    #[command(flatten)]
    changes: Changes,
    #[arg(
        long,
        help = "Back up the server first, and change nothing if that fails"
    )]
    backup: bool,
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
    let moved = args.changes.game_version.is_some();
    let update = ServerUpdate {
        name: args.changes.name,
        game_version: args.changes.game_version,
        software_version: args.changes.software_version,
        ports: args.changes.ports.into_iter().collect(),
        memory_max: args.changes.memory,
        jvm_args: args.changes.jvm_args.as_deref().map(split_args),
    };
    let client = app.client()?;
    if args.backup {
        let backup = create(app, &client, args.server.clone()).await?;
        app.output.note(format_args!("Backed up as {}", backup.id));
    }
    let route = UpdateServer {
        server: args.server,
    };
    let server = client.send(&route, &update).await?;
    app.output.show(&server, describe)?;
    if relaunch && !is_over(&server.status) {
        app.output.note(APPLY_NOTE);
    }
    if moved {
        warn(app, &client, &server).await;
    }
    Ok(())
}

async fn warn(app: &App, client: &Client, server: &Server) {
    let game = &server.game_version;
    let route = CheckContent {
        server: server.id.to_string(),
        game_version: game.clone(),
    };
    let checked = match client.send(&route, &()).await {
        Ok(checked) => checked,
        Err(error) => {
            app.output.note(format_args!(
                "Could not check if its content supports {game}: {error}"
            ));
            return;
        }
    };
    let issues: Vec<String> = checked
        .iter()
        .filter_map(|content| Some(format!("  {}: {}", content.name, issue(content)?)))
        .collect();
    if !issues.is_empty() {
        app.output.note(format_args!(
            "These may not work on {game}:\n{}",
            issues.join("\n")
        ));
    }
    if checked
        .iter()
        .any(|content| matches!(content.compatibility, Compatibility::Outdated { .. }))
    {
        app.output.note(format_args!(
            "Update them with `hestia server content update {}`",
            server.id
        ));
    }
}

fn issue(content: &CheckedContent) -> Option<String> {
    match &content.compatibility {
        Compatibility::Supported => None,
        Compatibility::Outdated { version } => Some(format!("update to {version}")),
        Compatibility::Unsupported => Some("no version for it".to_owned()),
        Compatibility::Unknown => Some("could not be checked".to_owned()),
    }
}
