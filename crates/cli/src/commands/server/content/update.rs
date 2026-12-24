use api::content::{ContentRequest, ListContent, ListContentUpdates};
use api::servers::GetServer;
use clap::Args;
use client::ClientError;

use super::install::install;
use super::pick;
use crate::app::App;

#[derive(Debug, Args)]
#[command(after_help = "Example:\n  hestia server content update survival\n  \
                  hestia server content update survival luckperms")]
pub struct Update {
    #[arg(help = "Server name or id")]
    server: String,
    #[arg(help = "Names or file names of the content [default: everything]")]
    content: Vec<String>,
}

pub async fn run(app: &App, args: Update) -> Result<(), ClientError> {
    let client = app.client()?;
    let route = GetServer {
        server: args.server,
    };
    let server = client.send(&route, &()).await?;
    let id = server.id.to_string();
    let files = client
        .send(
            &ListContent {
                server: id.clone(),
                kind: None,
            },
            &(),
        )
        .await?;
    let wanted = args
        .content
        .iter()
        .map(|content| pick(files.clone(), &server.name, content).map(|file| file.file_name))
        .collect::<Result<Vec<_>, _>>()?;
    let mut updates = client
        .send(
            &ListContentUpdates {
                server: id,
                kind: None,
            },
            &(),
        )
        .await?;
    updates.retain(|update| wanted.is_empty() || wanted.contains(&update.file_name));
    for update in &updates {
        let request = ContentRequest {
            provider: Some(update.provider.clone()),
            project_id: update.project_id.clone(),
            version_id: Some(update.version_id.clone()),
            kind: Some(update.kind),
        };
        install(app, &client, &server, &request).await?;
    }
    app.output.show(&updates, |updates| {
        if updates.is_empty() {
            "Everything is up to date".to_owned()
        } else {
            format!("Updated {} of {}", updates.len(), files.len())
        }
    })
}
