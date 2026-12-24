use api::catalog::{BodyFormat, GetProject, ProjectDetails};
use clap::Args;
use client::ClientError;

use super::scope::ScopeArgs;
use crate::app::App;
use crate::ui::date;

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server content show survival luckperms")]
pub struct Show {
    #[command(flatten)]
    scope: ScopeArgs,
    #[arg(help = "Project, as `hestia server content search` lists it")]
    project: String,
}

pub async fn run(app: &App, args: Show) -> Result<(), ClientError> {
    let client = app.client()?;
    let scope = args.scope.resolve(&client).await?;
    let route = GetProject {
        provider: scope.provider.id,
        project: args.project,
    };
    let details = client.send(&route, &()).await?;
    app.output.show(&details, describe)?;
    if matches!(details.format, BodyFormat::Html) {
        app.output
            .note("The description is HTML, add --json to read it");
    }
    Ok(())
}

fn describe(details: &ProjectDetails) -> String {
    let categories = Some(details.categories.join(", ")).filter(|names| !names.is_empty());
    let mut text: Vec<String> = [
        ("Categories:", categories),
        (
            "Followers:",
            details.followers.map(|count| count.to_string()),
        ),
        ("Updated:", details.updated.map(date)),
        ("License:", details.license.clone()),
        ("Source:", details.source_url.clone()),
        ("Issues:", details.issues_url.clone()),
        ("Wiki:", details.wiki_url.clone()),
        ("Discord:", details.discord_url.clone()),
    ]
    .into_iter()
    .filter_map(|(label, value)| Some(format!("{label:<11} {}", value?)))
    .collect();
    if matches!(details.format, BodyFormat::Markdown) {
        text.push(format!("\n{}", printable(details.body.trim())));
    }
    text.join("\n")
}

fn printable(body: &str) -> String {
    body.chars()
        .filter(|character| matches!(character, '\n' | '\t') || !character.is_control())
        .collect()
}
