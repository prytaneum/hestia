use api::packs::{GetPack, GetPackUpdate, InstallPack, PackRequest};
use clap::Args;
use client::ClientError;

use super::back_up;
use crate::app::App;
use crate::commands::server::start::preparing;
use crate::ui::usage_error;

#[derive(Debug, Args)]
pub struct Update {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(
        long,
        help = "Back up the server first, and change nothing if that fails"
    )]
    backup: bool,
}

pub async fn run(app: &App, args: Update) -> Result<(), ClientError> {
    let Update { server, backup } = args;
    let client = app.client()?;
    let route = GetPack {
        server: server.clone(),
    };
    let Some(pack) = client.send(&route, &()).await? else {
        usage_error(format_args!("{server} has no modpack"));
    };
    let Some(link) = pack.link else {
        usage_error(format_args!(
            "{} was installed from a file, install its new version with `hestia server pack install`",
            pack.name
        ));
    };
    let route = GetPackUpdate {
        server: server.clone(),
    };
    let Some(update) = client.send(&route, &()).await? else {
        app.output
            .note(format_args!("{} {} is up to date", pack.name, pack.version));
        return Ok(());
    };
    app.output.note(format_args!(
        "Updating {} from {} to {}",
        pack.name, pack.version, update.version
    ));
    if backup {
        back_up(app, &client, &server).await?;
    }
    let request = PackRequest {
        provider: Some(link.provider),
        project_id: link.project_id,
        version_id: Some(update.version_id),
    };
    let route = InstallPack {
        server: server.clone(),
        clean: false,
    };
    preparing(app, &client, &server, client.send(&route, &request)).await
}
