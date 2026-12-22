use std::path::Path;

use api::content::{ContentRequest, UploadContent};
use api::servers::GetServer;
use clap::Args;
use client::{Client, ClientError};

use super::install::install;
use super::{Kind, label};
use crate::app::App;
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
        return upload(app, &client, server, Path::new(&content)).await;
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

async fn upload(
    app: &App,
    client: &Client,
    server: String,
    path: &Path,
) -> Result<(), ClientError> {
    let failed = |source| ClientError::Io {
        target: path.display().to_string(),
        source,
    };
    let metadata = tokio::fs::metadata(path).await.map_err(failed)?;
    let Some(name) = path
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|_| metadata.is_file())
    else {
        usage_error(format_args!("{} is not a file", path.display()));
    };
    let file = tokio::fs::File::open(path).await.map_err(failed)?;
    let route = UploadContent {
        server,
        name: name.to_owned(),
    };
    let progress = app.output.progress();
    let sending = progress.clone();
    let imported = client
        .upload(&route, file, move |sent| {
            if sent < metadata.len() {
                sending.bytes("Uploading", sent, metadata.len());
            } else {
                sending.stage("Adding");
            }
        })
        .await?;
    drop(progress);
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
