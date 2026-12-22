mod create;
mod ls;

use clap::Subcommand;
use client::ClientError;

use self::create::Create;
use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum ServerCommand {
    #[command(visible_alias = "list", about = "List servers")]
    Ls,
    #[command(about = "Create a server and print its id")]
    Create(Create),
}

impl ServerCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls => ls::run(app).await,
            Self::Create(args) => create::run(app, args).await,
        }
    }
}
