use api::catalog::{Channel, ListProjectVersions, VersionQuery};
use clap::Args;
use client::ClientError;

use super::scope::ScopeArgs;
use crate::app::App;
use crate::ui::{Table, date};

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server content versions survival luckperms")]
pub struct Versions {
    #[command(flatten)]
    scope: ScopeArgs,
    #[arg(help = "Project, as `hestia server content search` lists it")]
    project: String,
}

pub async fn run(app: &App, args: Versions) -> Result<(), ClientError> {
    let client = app.client()?;
    let scope = args.scope.resolve(&client).await?;
    let query = VersionQuery {
        provider: scope.provider.id,
        project_id: args.project,
        kind: scope.kind,
        target: scope.target,
    };
    let versions = client.send(&ListProjectVersions {}, &query).await?;
    app.output.show(&versions, |versions| {
        Table::new(
            ["VERSION", "CHANNEL", "PUBLISHED", "ID"],
            versions.iter().map(|version| {
                [
                    version.number.clone(),
                    channel(version.channel).to_owned(),
                    date(version.published),
                    version.id.clone(),
                ]
            }),
        )
    })?;
    if versions.is_empty() {
        app.output.note(format_args!(
            "{} has no version that fits {}",
            query.project_id, scope.server.name
        ));
    }
    Ok(())
}

fn channel(channel: Channel) -> &'static str {
    match channel {
        Channel::Release => "release",
        Channel::Beta => "beta",
        Channel::Alpha => "alpha",
    }
}
