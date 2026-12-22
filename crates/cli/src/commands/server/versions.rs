use api::servers::ListSoftwareVersions;
use clap::Args;
use client::ClientError;

use crate::app::App;
use crate::ui::Table;

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server versions fabric --game-version 1.21.8")]
pub struct Versions {
    #[arg(help = "Server software, one of those `hestia server software` lists")]
    software: String,
    #[arg(long, value_name = "VERSION", help = "Minecraft version")]
    game_version: String,
}

pub async fn run(app: &App, args: Versions) -> Result<(), ClientError> {
    let route = ListSoftwareVersions {
        software: args.software,
        game_version: args.game_version,
    };
    let versions = app.client()?.send(&route, &()).await?;
    app.output.show(&versions, |versions| {
        Table::new(
            ["VERSION", "STABLE"],
            versions.iter().map(|version| {
                [
                    version.id.clone(),
                    if version.stable { "yes" } else { "" }.to_owned(),
                ]
            }),
        )
    })?;
    if versions.is_empty() {
        app.output.note(format_args!(
            "{} has no versions of its own, only --game-version applies",
            route.software
        ));
    }
    Ok(())
}
