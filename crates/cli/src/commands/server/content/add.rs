use std::path::Path;

use api::content::{ContentRequest, UploadContent};
use api::servers::GetServer;
use clap::Args;
use client::{Client, ClientError};

use super::install::install;
use super::{Kind, label};
use crate::app::App;
use crate::commands::server::transfer::upload;
use crate::ui::usage_error;

pub const DEFAULT_PROVIDER: &str = "modrinth";
pub const CURSEFORGE: &str = "curseforge";
const LOCAL_EXTENSIONS: [&str; 2] = ["jar", "zip"];

#[derive(Debug, Args)]
#[command(
    after_help = "Example:\n  hestia server content add survival luckperms\n  \
                  hestia server content add survival terralith --kind datapack\n  \
                  hestia server content add survival ./MyPlugin.jar"
)]
pub struct Add {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(help = "Project slug or id, or the path of a local .jar or .zip file")]
    content: String,
    #[command(flatten)]
    project: ProjectArgs,
}

#[derive(Debug, Args)]
struct ProjectArgs {
    #[arg(
        long,
        help = "Kind of the project [default: what the server's software loads]"
    )]
    kind: Option<Kind>,
    #[arg(
        long,
        value_name = "VERSION",
        help = "Version of the project [default: the newest one that fits]"
    )]
    version: Option<String>,
    #[arg(
        long,
        help = "Where the project is: modrinth or curseforge [default: modrinth]"
    )]
    provider: Option<String>,
}

pub async fn run(app: &App, args: Add) -> Result<(), ClientError> {
    let client = app.client()?;
    let Add {
        server,
        content,
        project,
    } = args;
    if is_local(&content) {
        if project.kind.is_some() || project.version.is_some() || project.provider.is_some() {
            usage_error("--kind, --version and --provider only apply to projects");
        }
        return add_file(app, &client, server, Path::new(&content)).await;
    }
    let server = client.send(&GetServer { server }, &()).await?;
    let request = ContentRequest {
        provider: project
            .provider
            .unwrap_or_else(|| DEFAULT_PROVIDER.to_owned()),
        project_id: content,
        version_id: project.version,
        kind: project.kind.map(Into::into),
    };
    let report = install(app, &client, &server, &request).await?;
    app.output.show(&report, |report| {
        format!("Added {}", report.installed.join(", "))
    })?;
    if !report.missing.is_empty() {
        app.output.note(format_args!(
            "These dependencies have no version that fits {}: {}",
            server.name,
            report.missing.join(", ")
        ));
    }
    Ok(())
}

async fn add_file(
    app: &App,
    client: &Client,
    server: String,
    path: &Path,
) -> Result<(), ClientError> {
    let imported = upload(app, client, path, |name| UploadContent { server, name }).await?;
    app.output.show(&imported, |imported| {
        let version = imported
            .source
            .as_ref()
            .map_or_else(String::new, |source| format!(" {}", source.version));
        format!("Added {} {}{version}", label(imported.kind), imported.name)
    })
}

fn is_local(content: &str) -> bool {
    Path::new(content).extension().is_some_and(|extension| {
        LOCAL_EXTENSIONS
            .iter()
            .any(|local| extension.eq_ignore_ascii_case(local))
    })
}
