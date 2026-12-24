use std::path::PathBuf;

use api::servers::{RemoveServerIcon, Server, SetServerIcon};
use clap::Subcommand;
use client::ClientError;

use super::is_over;
use super::transfer::upload;
use crate::app::App;

const APPLY_NOTE: &str = "Players see it in their server list after the server restarts";

#[derive(Debug, Subcommand)]
pub enum IconCommand {
    #[command(about = "Use an image as a server's icon, cropped to a square")]
    Set {
        #[arg(help = "Server name or id")]
        server: String,
        #[arg(help = "PNG or JPEG image")]
        image: PathBuf,
    },
    #[command(
        visible_alias = "remove",
        about = "Go back to the icon of the server's software"
    )]
    Rm {
        #[arg(help = "Server name or id")]
        server: String,
    },
}

impl IconCommand {
    pub async fn run(self, app: &App) -> Result<(), ClientError> {
        let client = app.client()?;
        let server = match self {
            Self::Set { server, image } => {
                upload(app, &client, &image, |_| SetServerIcon {
                    server,
                    background: None,
                    symbol: None,
                })
                .await?
            }
            Self::Rm { server } => client.send(&RemoveServerIcon { server }, &()).await?,
        };
        report(app, &server);
        Ok(())
    }
}

fn report(app: &App, server: &Server) {
    let change = if server.icon.is_some() {
        "Changed"
    } else {
        "Removed"
    };
    app.output
        .note(format_args!("{change} the icon of {}", server.name));
    if !is_over(&server.status) {
        app.output.note(APPLY_NOTE);
    }
}
