use api::packs::{InstallPack, UploadPack};
use clap::Args;
use client::ClientError;

use super::{Source, back_up};
use crate::app::App;
use crate::commands::server::start::preparing;
use crate::commands::server::transfer::upload;
use crate::ui::Confirm;

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server pack install modded cobblemon-fabric --backup\n  \
                  hestia server pack install modded ./my-pack.mrpack"
)]
pub struct Install {
    #[arg(help = "Server name or id")]
    server: String,
    #[command(flatten)]
    source: Source,
    #[arg(
        long,
        help = "Also remove the mods and plugins that are not from its modpack"
    )]
    clean: bool,
    #[arg(
        long,
        help = "Back up the server first, and change nothing if that fails"
    )]
    backup: bool,
    #[command(flatten)]
    confirm: Confirm,
}

pub async fn run(app: &App, args: Install) -> Result<(), ClientError> {
    let Install {
        server,
        source,
        clean,
        backup,
        confirm,
    } = args;
    let file = source.file().map(ToOwned::to_owned);
    let client = app.client()?;
    if clean {
        let backup = if backup { "" } else { ", without a backup" };
        confirm.ask(format_args!(
            "Remove the mods and plugins you added to {server}{backup}?"
        ));
    }
    if backup {
        back_up(app, &client, &server).await?;
    }
    if let Some(file) = file {
        let sent = upload(app, &client, &file, |name| UploadPack {
            server: server.clone(),
            name,
            clean,
        });
        return preparing(app, &client, &server, sent).await;
    }
    let route = InstallPack {
        server: server.clone(),
        clean,
    };
    let request = source.request();
    preparing(app, &client, &server, client.send(&route, &request)).await
}
