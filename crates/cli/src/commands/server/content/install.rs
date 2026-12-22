use api::content::{ContentRequest, InstallContent, InstallReport};
use api::events::{Event, WatchEvents};
use api::servers::Server;
use client::{Client, ClientError};

use crate::app::App;

pub async fn install(
    app: &App,
    client: &Client,
    server: &Server,
    request: &ContentRequest,
) -> Result<InstallReport, ClientError> {
    let mut events = client.open(&WatchEvents {}).await?;
    let mut watching = true;
    let progress = app.output.progress();
    progress.stage("Resolving");
    let route = InstallContent {
        server: server.id.to_string(),
    };
    let sent = client.send(&route, request);
    tokio::pin!(sent);
    loop {
        tokio::select! {
            report = &mut sent => return report,
            event = events.next(), if watching => match event {
                Ok(Event::InstallPlanned(event))
                    if event.id == server.id && event.project_id == request.project_id =>
                {
                    for item in event.items {
                        progress.note(format_args!("Installing {} {}", item.title, item.version));
                    }
                }
                Ok(Event::InstallProgress(event))
                    if event.id == server.id && event.project_id == request.project_id =>
                {
                    progress.bytes("Downloading", event.done, event.total);
                }
                Ok(_) => {}
                Err(_) => watching = false,
            }
        }
    }
}
