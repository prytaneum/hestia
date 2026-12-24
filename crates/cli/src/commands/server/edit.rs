use std::num::{NonZeroU16, NonZeroU32};

use api::content::{CheckContent, CheckedContent, Compatibility, ContentKind};
use api::servers::{GetServer, Server, ServerUpdate, UpdateServer};
use clap::{ArgAction, Args};
use client::{Client, ClientError};

use super::backup::create;
use super::{describe, is_over, parse_port, split_args};
use crate::app::App;
use crate::ui::{Confirm, parse_memory, usage_error};

const APPLY_NOTE: &str = "The server is running, launch changes apply the next time it starts";

const AUTOMATIC: &str = "auto";
const LOST_BLOCKS: &str = "Blocks and items from mods that can't run disappear from its worlds";
const UNKNOWN_SOFTWARE: &str = "server.unknown_software";

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server edit survival --game-version 1.21.5 --backup\n  \
                  hestia server edit survival --software purpur --backup\n  \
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
    #[command(flatten)]
    confirm: Confirm,
}

#[derive(Debug, Args)]
#[group(required = true, multiple = true)]
struct Changes {
    #[arg(long, help = "New name")]
    name: Option<String>,
    #[arg(
        long,
        help = "Other server software for a stopped server, one of those `hestia server software` lists"
    )]
    software: Option<String>,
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
    #[arg(
        long,
        value_name = "VERSION",
        value_parser = parse_java,
        help = "Java version to run on, such as 21, or auto for the one Minecraft needs"
    )]
    java: Option<JavaChoice>,
    #[arg(
        long,
        value_name = "true|false",
        action = ArgAction::Set,
        help = "Start again after a crash that is not in the first minute"
    )]
    restart_on_crash: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
struct JavaChoice(Option<NonZeroU32>);

fn parse_java(raw: &str) -> Result<JavaChoice, String> {
    if raw == AUTOMATIC {
        return Ok(JavaChoice(None));
    }
    raw.parse()
        .map(|major| JavaChoice(Some(major)))
        .map_err(|_| "expected a Java version such as 21, or auto".to_owned())
}

pub async fn run(app: &App, args: Edit) -> Result<(), ClientError> {
    let changes = args.changes;
    let moved = changes.software.is_some() || changes.game_version.is_some();
    let relaunch = moved
        || changes.software_version.is_some()
        || !changes.ports.is_empty()
        || changes.memory.is_some()
        || changes.jvm_args.is_some()
        || changes.java.is_some();
    let client = app.client()?;
    let current = client
        .send(
            &GetServer {
                server: args.server,
            },
            &(),
        )
        .await?;
    let switching = changes
        .software
        .as_ref()
        .is_some_and(|software| *software != current.software);
    if switching && !is_over(&current.status) {
        usage_error(format_args!(
            "stop {} before you change its software, with `hestia server stop {}`",
            current.name, current.id
        ));
    }
    let id = current.id.to_string();
    let checked = if moved {
        let software = changes.software.as_ref().unwrap_or(&current.software);
        let game = changes
            .game_version
            .as_ref()
            .unwrap_or(&current.game_version);
        let checked = check(app, &client, &current, software, game).await?;
        let runs = format!("{software} {game}");
        if warn(app, &checked, &runs) {
            let backup = if args.backup {
                ""
            } else {
                ", without a backup"
            };
            args.confirm.ask(format_args!(
                "Change {} to {runs} anyway{backup}?",
                current.name
            ));
        }
        checked
    } else {
        Vec::new()
    };
    if args.backup {
        let backup = create(app, &client, id.clone()).await?;
        app.output.note(format_args!("Backed up as {}", backup.id));
    }
    let update = ServerUpdate {
        name: changes.name,
        software: changes.software,
        game_version: changes.game_version,
        software_version: changes.software_version,
        ports: changes.ports.into_iter().collect(),
        memory_max: changes.memory,
        jvm_args: changes.jvm_args.as_deref().map(split_args),
        java: changes.java.map(|JavaChoice(java)| java),
        restart_on_crash: changes.restart_on_crash,
    };
    let server = client.send(&UpdateServer { server: id }, &update).await?;
    app.output.show(&server, describe)?;
    if relaunch && !is_over(&server.status) {
        app.output.note(APPLY_NOTE);
    }
    if checked
        .iter()
        .any(|content| matches!(content.compatibility, Compatibility::Outdated { .. }))
    {
        app.output.note(format_args!(
            "Update its content with `hestia server content update {}`",
            server.id
        ));
    }
    Ok(())
}

async fn check(
    app: &App,
    client: &Client,
    server: &Server,
    software: &str,
    game: &str,
) -> Result<Vec<CheckedContent>, ClientError> {
    let route = CheckContent {
        server: server.id.to_string(),
        software: Some(software.to_owned()),
        game_version: game.to_owned(),
    };
    match client.send(&route, &()).await {
        Ok(checked) => Ok(checked),
        Err(ClientError::Daemon { payload }) if payload.code == UNKNOWN_SOFTWARE => {
            Err(ClientError::Daemon { payload })
        }
        Err(error) => {
            app.output.note(format_args!(
                "Could not check the server's content: {error}"
            ));
            Ok(Vec::new())
        }
    }
}

fn warn(app: &App, checked: &[CheckedContent], runs: &str) -> bool {
    let issues: Vec<String> = checked
        .iter()
        .filter_map(|content| Some(format!("  {}: {}", content.name, issue(content, runs)?)))
        .collect();
    if !issues.is_empty() {
        app.output.note(format_args!(
            "These may not work on {runs}:\n{}",
            issues.join("\n")
        ));
    }
    if checked.iter().any(|content| {
        content.kind == ContentKind::Mod
            && matches!(content.compatibility, Compatibility::Unsupported)
    }) {
        app.output.note(LOST_BLOCKS);
    }
    checked.iter().any(|content| {
        matches!(
            content.compatibility,
            Compatibility::Outdated { .. } | Compatibility::Unsupported
        )
    })
}

fn issue(content: &CheckedContent, runs: &str) -> Option<String> {
    match &content.compatibility {
        Compatibility::Supported => None,
        Compatibility::Outdated { version } => Some(format!("update to {version}")),
        Compatibility::Unsupported => Some(format!("no version for {runs}")),
        Compatibility::Unknown => Some("could not be checked".to_owned()),
    }
}
