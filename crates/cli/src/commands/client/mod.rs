mod ls;
mod rm;

use clap::Subcommand;
use client::ClientError;

use self::rm::Rm;
use crate::app::App;

#[derive(Debug, Subcommand)]
pub enum ClientCommand {
    #[command(visible_alias = "list", about = "List paired clients")]
    Ls,
    #[command(visible_alias = "revoke", about = "Revoke a paired client")]
    Rm(Rm),
}

impl ClientCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        match self {
            Self::Ls => ls::run(app).await,
            Self::Rm(args) => rm::run(app, args).await,
        }
    }
}
