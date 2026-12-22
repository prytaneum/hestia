mod create;
mod edit;
mod ls;
mod props;

use api::servers::{GetServer, RemoveServer, Server};
use clap::Subcommand;
use client::ClientError;

use self::create::Create;
use self::edit::Edit;
use self::props::PropsCommand;
use crate::app::App;
use crate::ui::{Confirm, date};

#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    #[command(visible_alias = "list", about = "List servers")]
    Ls,
    #[command(about = "Create a server and print its id")]
    Create(Create),
    #[command(visible_alias = "inspect", about = "Show a server")]
    Show {
        #[arg(help = "Server name or id")]
        server: String,
    },
    #[command(about = "Rename a server or change its Minecraft version")]
    Edit(Edit),
    #[command(visible_alias = "remove", about = "Remove a server and all its files")]
    Rm {
        #[arg(help = "Server name or id")]
        server: String,
        #[command(flatten)]
        confirm: Confirm,
    },
    #[command(subcommand, about = "Manage a server's server.properties")]
    Props(PropsCommand),
}

impl ServerCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls => ls::run(app).await,
            Self::Create(args) => create::run(app, args).await,
            Self::Show { server } => {
                let server = app.client()?.send(&GetServer { server }, &()).await?;
                app.output.show(&server, describe)
            }
            Self::Edit(args) => edit::run(app, args).await,
            Self::Rm { server, confirm } => {
                let client = app.client()?;
                let server = client.send(&GetServer { server }, &()).await?;
                let label = format!("{} ({})", server.name, server.id);
                confirm.ask(format_args!(
                    "Remove server {label} and all its files? This cannot be undone."
                ));
                let server = server.id.to_string();
                client.send(&RemoveServer { server }, &()).await?;
                app.output.note(format_args!("Removed server {label}"));
                Ok(())
            }
            Self::Props(command) => command.run(app).await,
        }
    }
}

pub fn describe(server: &Server) -> String {
    format!(
        "Name:     {}\nId:       {}\nSoftware: {}\nVersion:  {}\nCreated:  {}",
        server.name,
        server.id,
        server.software,
        server.game_version,
        date(server.created_at)
    )
}
