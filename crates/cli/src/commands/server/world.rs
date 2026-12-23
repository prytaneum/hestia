use std::path::PathBuf;

use api::worlds::{DownloadWorld, ListWorlds, RemoveWorld, UseWorld};
use clap::Subcommand;
use client::{Client, ClientError};

use super::transfer::download;
use crate::app::App;
use crate::ui::{Confirm, Table, date, usage_error};

#[derive(Debug, Subcommand)]
pub enum WorldCommand {
    #[command(visible_alias = "list", about = "List a server's worlds")]
    Ls {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Choose the world a server runs")]
    Use {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name of the world")]
        world: String,
    },
    #[command(about = "Download a world of a stopped server as a .zip")]
    Get {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name of the world")]
        world: String,
        #[arg(help = "Where to save it [default: the current folder]")]
        target: Option<PathBuf>,
    },
    #[command(
        visible_alias = "remove",
        about = "Remove a world of a stopped server, which generates a new one if it ran it"
    )]
    Rm {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "Name of the world")]
        world: String,
        #[command(flatten)]
        confirm: Confirm,
    },
}

impl WorldCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        match self {
            Self::Ls { server } => {
                let route = ListWorlds { server };
                let worlds = client.send(&route, &()).await?;
                app.output.show(&worlds, |worlds| {
                    Table::new(
                        ["NAME", "IN USE", "LAST PLAYED"],
                        worlds.iter().map(|world| {
                            [
                                world.name.clone(),
                                if world.active { "yes" } else { "no" }.to_owned(),
                                world.last_played.map_or_else(|| "-".to_owned(), date),
                            ]
                        }),
                    )
                })?;
                if worlds.is_empty() {
                    app.output.note(format_args!(
                        "No worlds yet, the server generates one when it starts, or add one with \
                         `hestia server content add {} world.zip`",
                        route.server
                    ));
                }
                Ok(())
            }
            Self::Use { server, world } => {
                let note = format!("{server} runs {world} the next time it starts");
                client.send(&UseWorld { server, world }, &()).await?;
                app.output.note(note);
                Ok(())
            }
            Self::Get {
                server,
                world,
                target,
            } => {
                let target = target
                    .unwrap_or_else(|| PathBuf::from(format!("{}.zip", world.replace('/', "-"))));
                download(app, &client, &DownloadWorld { server, world }, &target).await
            }
            Self::Rm {
                server,
                world,
                confirm,
            } => {
                ensure(&client, &server, &world).await?;
                confirm.ask(format_args!(
                    "Remove the world {world} from {server}? This cannot be undone."
                ));
                let note = format!("Removed {world}");
                client.send(&RemoveWorld { server, world }, &()).await?;
                app.output.note(note);
                Ok(())
            }
        }
    }
}

async fn ensure(client: &Client, server: &str, world: &str) -> Result<(), ClientError> {
    let route = ListWorlds {
        server: server.to_owned(),
    };
    let worlds = client.send(&route, &()).await?;
    if worlds.iter().all(|found| found.name != world) {
        usage_error(format_args!("{server} has no world named {world:?}"));
    }
    Ok(())
}
