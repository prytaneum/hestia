mod backup;
mod console;
mod content;
mod create;
mod edit;
mod exec;
mod feed;
mod files;
mod icon;
mod import;
mod logs;
mod ls;
mod pack;
mod player;
mod props;
mod schedule;
mod software;
mod start;
mod stop;
mod transfer;
mod versions;
mod world;

use std::num::NonZeroU16;

use api::servers::{
    DuplicateServer, GetServer, GetSoftwareUpdate, RemoveServer, Server, ServerCopy, ServerStatus,
};
use clap::Subcommand;
use client::ClientError;

use self::backup::BackupCommand;
use self::content::ContentCommand;
use self::create::Create;
use self::edit::Edit;
use self::exec::Exec;
use self::files::FilesCommand;
use self::icon::IconCommand;
use self::import::Import;
use self::logs::Logs;
use self::pack::PackCommand;
use self::player::{PlayerCommand, WhitelistCommand};
use self::props::PropsCommand;
use self::schedule::ScheduleCommand;
use self::stop::Stop;
use self::versions::Versions;
use self::world::WorldCommand;
use crate::app::App;
use crate::ui::{Confirm, date, memory};

const GAME_PORT: &str = "game";

#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    #[command(visible_alias = "list", about = "List servers")]
    Ls,
    #[command(about = "Create a server, install it and print its id")]
    Create(Create),
    #[command(about = "Import a server from a folder or .zip, install it and print its id")]
    Import(Import),
    #[command(about = "Copy a server's worlds, content and settings to a new one")]
    Duplicate {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name of the new server")]
        name: String,
        #[arg(long, help = "Also copy its scheduled tasks")]
        tasks: bool,
    },
    #[command(about = "Download everything a server needs, without starting it")]
    Install {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(visible_alias = "inspect", about = "Show a server")]
    Show {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(
        about = "Change a server's name, software, versions, ports, memory, Java or crash restart"
    )]
    Edit(Edit),
    #[command(about = "Start a server and wait until players can join")]
    Start {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Save and stop a server")]
    Stop(Stop),
    #[command(about = "Stop a server if it is running, then start it")]
    Restart {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Open an interactive console on a server")]
    Console {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Run a console command on a server")]
    Exec(Exec),
    #[command(about = "Show a server's output")]
    Logs(Logs),
    #[command(visible_alias = "remove", about = "Remove a server and all its files")]
    Rm {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(long, help = "Also remove its backups, which are kept otherwise")]
        backups: bool,
        #[command(flatten)]
        confirm: Confirm,
    },
    #[command(about = "List the server software a daemon can run")]
    Software,
    #[command(about = "List the versions of a server software")]
    Versions(Versions),
    #[command(subcommand, about = "Manage a server's server.properties")]
    Props(PropsCommand),
    #[command(subcommand, about = "Change the icon of a server")]
    Icon(IconCommand),
    #[command(subcommand, about = "Manage a server's players")]
    Player(PlayerCommand),
    #[command(subcommand, about = "Turn a server's whitelist on or off")]
    Whitelist(WhitelistCommand),
    #[command(subcommand, about = "Manage a server's plugins, mods and data packs")]
    Content(ContentCommand),
    #[command(subcommand, about = "Manage a server's modpack")]
    Pack(PackCommand),
    #[command(subcommand, about = "Manage a server's worlds")]
    World(WorldCommand),
    #[command(subcommand, about = "Manage a server's files")]
    Files(FilesCommand),
    #[command(subcommand, about = "Back up servers and restore them")]
    Backup(BackupCommand),
    #[command(
        subcommand,
        about = "Schedule a server's backups, restarts, stops, starts and commands"
    )]
    Schedule(ScheduleCommand),
}

impl ServerCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls => ls::run(app).await,
            Self::Create(args) => create::run(app, args).await,
            Self::Import(args) => import::run(app, args).await,
            Self::Duplicate {
                server,
                name,
                tasks,
            } => {
                let progress = app.output.progress();
                progress.stage("Copying the server");
                let route = DuplicateServer { server };
                let copy = ServerCopy { name, tasks };
                let server = app.client()?.send(&route, &copy).await?;
                drop(progress);
                created(app, &server)
            }
            Self::Install { server } => start::install(app, server).await,
            Self::Show { server } => {
                let client = app.client()?;
                let server = client.send(&GetServer { server }, &()).await?;
                app.output.show(&server, describe)?;
                let id = server.id.to_string();
                let route = GetSoftwareUpdate { server: id.clone() };
                if let Ok(Some(update)) = client.send(&route, &()).await {
                    app.output.note(format_args!(
                        "{} {} is available, install it with `hestia server edit {id} \
                         --software-version {}`",
                        server.software, update.id, update.id
                    ));
                }
                Ok(())
            }
            Self::Edit(args) => edit::run(app, args).await,
            Self::Start { server } => start::run(app, server).await,
            Self::Stop(args) => stop::run(app, args).await,
            Self::Restart { server } => start::restart(app, server).await,
            Self::Console { server } => console::run(app, server).await,
            Self::Exec(args) => exec::run(app, args).await,
            Self::Logs(args) => logs::run(app, args).await,
            Self::Rm {
                server,
                backups,
                confirm,
            } => {
                let client = app.client()?;
                let server = client.send(&GetServer { server }, &()).await?;
                let label = format!("{} ({})", server.name, server.id);
                let removed = if backups {
                    "all its files and backups"
                } else {
                    "all its files"
                };
                confirm.ask(format_args!(
                    "Remove server {label} and {removed}? This cannot be undone."
                ));
                let server = server.id.to_string();
                client.send(&RemoveServer { server, backups }, &()).await?;
                app.output.note(format_args!("Removed server {label}"));
                Ok(())
            }
            Self::Software => software::run(app).await,
            Self::Versions(args) => versions::run(app, args).await,
            Self::Props(command) => command.run(app).await,
            Self::Icon(command) => command.run(app).await,
            Self::Player(command) => command.run(app).await,
            Self::Whitelist(command) => command.run(app).await,
            Self::Content(command) => command.run(app).await,
            Self::Pack(command) => command.run(app).await,
            Self::World(command) => command.run(app).await,
            Self::Files(command) => command.run(app).await,
            Self::Backup(command) => command.run(app).await,
            Self::Schedule(command) => command.run(app).await,
        }
    }
}

pub fn created(app: &App, server: &Server) -> Result<(), ClientError> {
    app.output.show(server, |server| server.id)?;
    app.output.note(format_args!(
        "Created server {} on port {}",
        server.name,
        game_port(server)
    ));
    Ok(())
}

pub fn describe(server: &Server) -> String {
    format!(
        "Name:     {}\nId:       {}\nStatus:   {}\nSoftware: {}\nVersion:  {}\nPorts:    {}\nMemory:   {}\nJava:     {}\nJVM args: {}\nRestart:  {}\nCreated:  {}",
        server.name,
        server.id,
        state(&server.status),
        software(server),
        server.game_version,
        server
            .ports
            .iter()
            .map(|(name, port)| format!("{name} {port}"))
            .collect::<Vec<_>>()
            .join(", "),
        memory(server.memory_max),
        server
            .java
            .map_or_else(|| "automatic".to_owned(), |java| java.to_string()),
        if server.jvm_args.is_empty() {
            "none".to_owned()
        } else {
            server.jvm_args.join(" ")
        },
        if server.restart_on_crash {
            "after a crash"
        } else {
            "never"
        },
        date(server.created_at)
    )
}

pub fn software(server: &Server) -> String {
    match &server.software_version {
        Some(version) => format!("{} {version}", server.software),
        None => server.software.clone(),
    }
}

pub fn state(status: &ServerStatus) -> &'static str {
    match status {
        ServerStatus::Stopped => "stopped",
        ServerStatus::Resolving => "resolving",
        ServerStatus::Copying { .. } => "copying files",
        ServerStatus::Java { .. } => "installing java",
        ServerStatus::Downloading { .. } => "downloading",
        ServerStatus::Processing => "processing",
        ServerStatus::Starting => "starting",
        ServerStatus::Running => "running",
        ServerStatus::Stopping => "stopping",
        ServerStatus::Failed { .. } => "failed",
    }
}

pub fn game_port(server: &Server) -> String {
    server
        .ports
        .get(GAME_PORT)
        .map_or_else(|| "-".to_owned(), u16::to_string)
}

pub fn parse_port(raw: &str) -> Result<(String, NonZeroU16), String> {
    let (name, port) = raw.split_once('=').unwrap_or((GAME_PORT, raw));
    port.parse()
        .map(|port| (name.to_owned(), port))
        .map_err(|_| "expected a port from 1 to 65535, such as 25570 or rcon=25580".to_owned())
}

pub fn split_args(raw: &str) -> Vec<String> {
    raw.split_whitespace().map(str::to_owned).collect()
}

pub fn is_over(status: &ServerStatus) -> bool {
    matches!(status, ServerStatus::Stopped | ServerStatus::Failed { .. })
}
